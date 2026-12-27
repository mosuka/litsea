//! What several commands write to standard output.

use std::io::{self, Write};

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
