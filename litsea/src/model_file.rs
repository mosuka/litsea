//! Writing model files.
//!
//! [`Model::check_destination`](crate::Model::check_destination) and
//! [`Model::save`](crate::Model::save) are the public side of this.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::error::{LitseaError, Result};
use crate::model::is_model;

/// Names the file that a model is written to before it takes the place of
/// `path`: one in the same directory, so that it can be renamed, and another
/// for each call, since the threads of a process can train at the same time.
fn temporary_path(path: &Path) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    path.with_file_name(format!(".litsea-{}-{number}.tmp", std::process::id()))
}

/// Makes the error for a model file that cannot be written.
fn cannot_write(path: &Path, error: &io::Error) -> LitseaError {
    let message = format!("cannot write {}: {error}", path.display());
    LitseaError::Io(io::Error::new(error.kind(), message))
}

/// Checks that a model can be written, before the work that makes it.
///
/// # Arguments
/// * `path` - Where the model goes.
///
/// # Errors
/// Returns an I/O error if the file cannot be written, and
/// [`LitseaError::InvalidInput`] if there is a file that is not a model: it
/// is then most likely a corpus, given in the wrong place.
pub(crate) fn check(path: &Path) -> Result<()> {
    if path.is_dir() {
        return Err(cannot_write(path, &io::Error::other("it is a directory")));
    }
    if !path.exists() {
        // A new file shows whether the directory takes one of this name. A
        // link to a file that is not there has the name already.
        let new = if path.is_symlink() { temporary_path(path) } else { path.to_path_buf() };
        File::create_new(&new).map_err(|e| cannot_write(path, &e))?;
        fs::remove_file(&new)?;
    } else if path.is_file() {
        // Opened for writing, but not truncated.
        OpenOptions::new().write(true).open(path).map_err(|e| cannot_write(path, &e))?;
        // A model of another version can be replaced too.
        let mut head = Vec::new();
        File::open(path)?.take(200).read_to_end(&mut head)?;
        if !head.is_empty() && !is_model(&head) {
            return Err(LitseaError::InvalidInput(format!(
                "{} exists and is not a model, so no model is written there",
                path.display()
            )));
        }
    }
    Ok(())
}

/// Writes a model file. A model that is there already stays as it is until
/// the new one is complete, so an error such as a full disk does not lose it.
///
/// # Arguments
/// * `path` - Where the model goes.
/// * `model` - The content of the file.
///
/// # Errors
/// Returns an I/O error that names the file if it cannot be written.
pub(crate) fn write(path: &Path, model: &[u8]) -> Result<()> {
    // The file that a link points to is replaced, not the link.
    let place = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let temporary = temporary_path(&place);
    if place.is_file() || !place.exists() {
        if let Ok(mut file) = File::create_new(&temporary) {
            let written = file.write_all(model);
            drop(file);
            if let Ok(old) = fs::metadata(&place) {
                // Not an error: the model matters more than its permissions.
                let _ = fs::set_permissions(&temporary, old.permissions());
            }
            let replaced = written.is_ok() && fs::rename(&temporary, &place).is_ok();
            if !replaced {
                let _ = fs::remove_file(&temporary);
            }
            written.map_err(|e| cannot_write(path, &e))?;
            if replaced {
                return Ok(());
            }
        }
    }
    // What is there is no regular file, such as /dev/stdout, or its directory
    // takes no other file.
    fs::write(path, model).map_err(|e| cannot_write(path, &e))
}

#[cfg(test)]
mod tests {
    use super::*;

    use tempfile::TempDir;

    /// The names of the files in a directory.
    fn names(dir: &TempDir) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir.path())
            .expect("read_dir")
            .map(|entry| entry.expect("entry").file_name().into_string().expect("UTF-8"))
            .collect();
        names.sort();
        names
    }

    #[test]
    fn test_check_leaves_no_file() {
        let dir = TempDir::new().expect("a directory");
        let model = dir.path().join("a.model");
        check(&model).expect("a new file");
        assert!(names(&dir).is_empty());
        // Only the first line counts, whatever the version.
        let models = [
            "",
            "litsea-model v1\nlanguage\tjapanese\n",
            "litsea-model v9\n",
            "litsea-segmentation v4\nUW4:a\t0.5\n0\n",
            "litsea-two-stage v1\n",
            "BC1:AA\t0.5\n0\n",
        ];
        for content in models {
            fs::write(&model, content).expect("write");
            check(&model).expect("a model, or an empty file");
            assert_eq!(fs::read_to_string(&model).expect("read"), content);
        }
        assert_eq!(names(&dir), ["a.model"]);
    }

    #[test]
    fn test_check_refuses_what_is_no_place_for_a_model() {
        let dir = TempDir::new().expect("a directory");
        for place in ["", ".", "no/a.model", "a/"] {
            let place = dir.path().join(place);
            let error = check(&place).expect_err("no file can be there");
            assert!(matches!(error, LitseaError::Io(_)), "{error:?}");
            assert!(error.to_string().starts_with("cannot write "), "{error}");
        }
        // Names that no file can have.
        for place in [String::new(), "a".repeat(300), "a\0b".to_string()] {
            let place = if place.is_empty() { PathBuf::new() } else { dir.path().join(place) };
            let error = check(&place).expect_err("no file can have the name");
            assert!(error.to_string().starts_with("cannot write "), "{error}");
        }
        let corpus = dir.path().join("corpus.txt");
        for content in ["a b\n", "12:30\t5\n", "a\tb\n", "UW4:a\tb\n", "\n", "\u{0}\u{FFFD}"] {
            fs::write(&corpus, content).expect("write");
            let error = check(&corpus).expect_err("a corpus");
            assert!(matches!(error, LitseaError::InvalidInput(_)), "{error:?}");
            assert!(error.to_string().contains("corpus.txt exists and is not a model"), "{error}");
        }
        assert_eq!(names(&dir), ["corpus.txt"]);
    }

    #[test]
    fn test_threads_write_to_one_directory() {
        let dir = TempDir::new().expect("a directory");
        // A thread that finds its temporary file taken writes in place.
        let model = dir.path().join("a.model");
        assert_ne!(temporary_path(&model), temporary_path(&model));
        std::thread::scope(|scope| {
            for thread in 0..8 {
                let dir = &dir;
                scope.spawn(move || {
                    let model = dir.path().join(format!("{thread}.model"));
                    for round in 0..50 {
                        check(&model).expect("check");
                        write(&model, format!("litsea-model v1\n{round}\n").as_bytes())
                            .expect("write");
                    }
                });
            }
        });
        let expected: Vec<String> = (0..8).map(|thread| format!("{thread}.model")).collect();
        assert_eq!(names(&dir), expected);
        for name in expected {
            let content = fs::read_to_string(dir.path().join(name)).expect("read");
            assert_eq!(content, "litsea-model v1\n49\n");
        }
    }

    #[cfg(unix)]
    #[test]
    fn test_write_keeps_a_link_and_the_permissions() {
        use std::os::unix::fs::{PermissionsExt, symlink};

        let dir = TempDir::new().expect("a directory");
        let (model, link) = (dir.path().join("a.model"), dir.path().join("link"));
        fs::write(&model, "0\n").expect("write");
        fs::set_permissions(&model, fs::Permissions::from_mode(0o640)).expect("permissions");
        symlink(&model, &link).expect("symlink");
        write(&link, b"1\n").expect("write");
        assert!(fs::symlink_metadata(&link).expect("metadata").is_symlink());
        assert_eq!(fs::read_to_string(&model).expect("read"), "1\n");
        assert_eq!(fs::metadata(&model).expect("metadata").permissions().mode() & 0o777, 0o640);
        assert_eq!(names(&dir), ["a.model", "link"]);
    }
}
