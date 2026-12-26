//! What several commands write: model files, and text on standard output.

use std::error::Error;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use litsea::{AdaBoost, TwoStageLearner};

/// Names the file that a model is written to before it takes the place of
/// `path`: one in the same directory, so that it can be renamed.
fn temporary_path(path: &Path) -> PathBuf {
    path.with_file_name(format!(".litsea-{}.tmp", std::process::id()))
}

/// Checks that a model can be written, before the work that makes it.
///
/// # Arguments
/// * `path` - Where the model goes.
///
/// # Errors
/// Returns an error if the file cannot be written, or if there is a file
/// that is not a model: it is then most likely a corpus, given last because
/// the model was forgotten.
pub(crate) fn check_model_file(path: &Path) -> Result<(), Box<dyn Error>> {
    let cannot_write = |e: io::Error| format!("cannot write {}: {}", path.display(), e);
    // A name that ends with a separator can only be that of a directory.
    if path.is_dir() || path.to_string_lossy().ends_with(std::path::is_separator) {
        return Err(format!("cannot write {}: it is a directory", path.display()).into());
    }
    if !path.exists() {
        // A new file next to it shows whether the directory takes one.
        let temporary = temporary_path(path);
        File::create_new(&temporary).map_err(cannot_write)?;
        fs::remove_file(&temporary)?;
    } else if path.is_file() {
        // Opened for writing, but not truncated.
        OpenOptions::new().write(true).open(path).map_err(cannot_write)?;
        let is_model = path.metadata()?.len() == 0
            || AdaBoost::default().load_model_from_path(path).is_ok()
            || TwoStageLearner::new().load_model_from_path(path).is_ok();
        if !is_model {
            return Err(format!(
                "{} exists and is not a model; the last argument is where the model goes",
                path.display()
            )
            .into());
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
/// Returns an error that names the file if it cannot be written.
pub(crate) fn write_model_file(path: &Path, model: &[u8]) -> Result<(), Box<dyn Error>> {
    let cannot_write = |e: io::Error| format!("cannot write {}: {}", path.display(), e);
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
            written.map_err(cannot_write)?;
            if replaced {
                return Ok(());
            }
        }
    }
    // What is there is no regular file, such as /dev/stdout, or its directory
    // takes no other file.
    fs::write(path, model).map_err(cannot_write)?;
    Ok(())
}

/// Writes text to standard output. That the reader has closed the pipe, as
/// `grep -q` does once it has a match, is no error.
///
/// # Arguments
/// * `text` - The text.
///
/// # Errors
/// Returns any other write error.
pub(crate) fn print_text(text: &str) -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    match stdout.write_all(text.as_bytes()).and_then(|()| stdout.flush()) {
        Err(e) if e.kind() != io::ErrorKind::BrokenPipe => Err(e),
        _ => Ok(()),
    }
}
