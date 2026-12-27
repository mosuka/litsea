//! The `segment` command.

use std::error::Error;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;

use clap::Args;

use litsea::{LitseaError, Model, ModelKind, SegmentBuffer, Segmenter, Upos};

use crate::input::{lines_without_bom, load_user_dictionary};

/// Arguments for the segment command.
#[derive(Debug, Args)]
#[command(
    about = "Segment sentences",
    long_about = "Segment the sentences of standard input, one per line.\n\n\
        A segmentation model gives the words, and a POS model the words and their UPOS tags \
        (word/NOUN)."
)]
pub(crate) struct SegmentArgs {
    /// Leave out the tags of a POS model
    #[arg(long)]
    no_pos: bool,

    /// Output format (issue #358): "space" (tokens separated by single
    /// spaces) or "tsv" (tokens separated by tabs, a format of a corpus for
    /// `train` and `evaluate`; a token may be a literal space). With "tsv",
    /// an input line that still contains a tab once trimmed is an error,
    /// since no token can hold a tab
    #[arg(long, default_value = "space", value_parser = ["space", "tsv"])]
    format: String,

    /// Number of worker threads for batch segmentation (issue #185). The
    /// default (1) keeps the current single-threaded behavior; with N > 1,
    /// lines are processed in parallel and written in input order, so the
    /// output is byte-identical either way
    #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u16).range(1..))]
    threads: u16,

    /// User dictionary (issues #263, #264, #276): a UTF-8 file with one
    /// word per line, optionally followed by a TAB and a UPOS tag. Every
    /// occurrence of a registered word is emitted as one token (a boundary
    /// at each edge, none inside; overlapping occurrences are resolved
    /// leftmost-longest). A POS model gives a token that is a tagged word
    /// the registered tag; a tagged word of one character changes no
    /// boundary and retags only the tokens that are exactly that
    /// character. Untagged words of one character and empty lines are
    /// ignored
    #[arg(long, value_name = "FILE")]
    user_words: Option<PathBuf>,

    /// Flip-ratio gate for --user-words, in 0.0..=1.0: an occurrence is
    /// applied only if the share of the model's margin it overturns is at
    /// most this value (0.0: only where the model already agrees; 1.0:
    /// always). Without it every occurrence is applied
    #[arg(long, value_name = "RATIO", requires = "user_words")]
    user_words_gate: Option<f64>,

    /// Model URI: a plain path, file:// path, or http(s):// URL
    model_uri: String,
}

/// Appends the tokens of one segmented line to `out`, separated by `SEP`
/// (the `segment` output: a space with `--format space`, a tab with
/// `--format tsv`).
///
/// The separator is a const parameter so that each token pushes a constant
/// byte, as the output loop did before `--format`; a separator passed at
/// run time goes through UTF-8 encoding on every token, which cost the
/// default output up to 1.5% more instructions on the bench corpora of the
/// bundled models (issue #358).
///
/// # Arguments
/// * `out` - The output line being built.
/// * `line` - The segmented line the ranges index into.
/// * `ranges` - The token byte ranges, in order.
fn push_tokens<const SEP: char>(out: &mut String, line: &str, ranges: &[(usize, usize)]) {
    for (k, &(start, end)) in ranges.iter().enumerate() {
        if k > 0 {
            out.push(SEP);
        }
        out.push_str(&line[start..end]);
    }
}

/// [`push_tokens`] with its separator chosen: `(out, line, ranges)`.
type PushTokens = fn(&mut String, &str, &[(usize, usize)]);

/// [`push_tagged_tokens`] with its separator chosen:
/// `(out, line, ranges, tags)`.
type PushTaggedTokens = fn(&mut String, &str, &[(usize, usize)], &[Upos]);

/// Appends the `word/TAG` rendering of one tagged line to `out`, tokens
/// separated by `SEP` (the `segment` output of a POS model: a space with
/// `--format space`, a tab with `--format tsv`). The separator is a const
/// parameter for the reason given on [`push_tokens`].
///
/// # Arguments
/// * `out` - The output line being built.
/// * `line` - The segmented line the ranges index into.
/// * `ranges` - The token byte ranges, in order.
/// * `tags` - One tag per range.
fn push_tagged_tokens<const SEP: char>(
    out: &mut String,
    line: &str,
    ranges: &[(usize, usize)],
    tags: &[Upos],
) {
    use std::fmt::Write as _;
    for (k, (&(start, end), tag)) in ranges.iter().zip(tags).enumerate() {
        if k > 0 {
            out.push(SEP);
        }
        // Writing into a String cannot fail.
        let _ = write!(out, "{}/{}", &line[start..end], tag);
    }
}

/// Writes one output line, treating a closed downstream pipe as normal
/// termination.
///
/// # Arguments
/// * `writer` - The output writer.
/// * `line` - The line to write (a newline is appended).
///
/// # Returns
/// `Ok(true)` to continue writing, `Ok(false)` when the downstream consumer
/// closed the pipe (e.g. `litsea segment model | head -1`), or the original
/// error for any other I/O failure.
fn write_output_line<W: Write>(writer: &mut W, line: &str) -> io::Result<bool> {
    match writeln!(writer, "{}", line) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(false),
        Err(e) => Err(e),
    }
}

/// Flushes the output writer, treating a closed downstream pipe as normal
/// termination.
///
/// # Arguments
/// * `writer` - The output writer to flush.
///
/// # Returns
/// `Ok(())` on success or broken pipe; any other I/O error is returned so it
/// is surfaced instead of being lost in the writer's drop.
fn flush_output<W: Write>(writer: &mut W) -> io::Result<()> {
    match writer.flush() {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        Err(e) => Err(e),
    }
}

/// Reads the input lines of `segment`, as [`lines_without_bom`] does, and
/// with `--format tsv` (`reject_tabs`) fails at the first line that still
/// contains a tab once trimmed (issue #358).
///
/// A tab cannot be written inside a token of the tab-separated output, and
/// no litsea corpus format can hold one. Both the sequential and the
/// parallel paths read through this iterator, so both segment and write
/// every line before the failing one, then stop.
///
/// # Arguments
/// * `reader` - The input (stdin).
/// * `reject_tabs` - Whether a line with a tab is an error.
///
/// # Returns
/// The lines without their terminators; an `InvalidData` error naming the
/// line (counted from 1, empty lines included) for a line with a tab; or
/// the read error of a line.
fn segment_input_lines<R: BufRead>(
    reader: R,
    reject_tabs: bool,
) -> impl Iterator<Item = io::Result<String>> {
    lines_without_bom(reader).enumerate().map(move |(index, line)| {
        let line = line?;
        if reject_tabs && line.trim().contains('\t') {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "input line {} contains a tab, which --format tsv cannot write inside a \
                     token; replace the tabs first (for example with tr '\\t' ' ')",
                    index + 1
                ),
            ));
        }
        Ok(line)
    })
}

/// Lines read per parallel chunk (issue #185): large enough to amortize the
/// per-chunk thread spawns and per-worker state reuse, small enough to
/// bound memory on unbounded streams.
const PARALLEL_CHUNK_LINES: usize = 4096;

/// Processes input lines through `process` across `threads` worker threads,
/// writing outputs to `writer` in input order (issue #185).
///
/// Lines are read in chunks of [`PARALLEL_CHUNK_LINES`]; each chunk is
/// split into `threads` contiguous slices, and each worker appends one
/// newline-terminated output line per non-empty trimmed input line to a
/// per-worker output buffer, using its own entry of `states` (worker-local
/// scratch, reused across chunks). The main thread then writes the worker
/// buffers in slice order, so the overall output is byte-identical to the
/// sequential loop: same byte order mark, trim and empty-line-skip
/// behavior (lines come from [`segment_input_lines`], as on the sequential
/// path), same order. A downstream broken pipe terminates successfully,
/// matching [`write_output_line`].
///
/// An error from `lines` ends the input: the lines of the chunk read before
/// it are processed and written first, so the output stops at the same line
/// as on the sequential path (issue #358), and then the error is returned.
///
/// # Arguments
/// * `threads` - Number of worker threads (`states.len()` must match).
/// * `states` - One reusable worker-local state per thread.
/// * `process` - Renders one trimmed, non-empty input line into the output
///   buffer (no trailing newline; the driver adds it).
/// * `lines` - The input lines ([`segment_input_lines`] over stdin).
/// * `writer` - The output sink (stdout).
///
/// # Returns
/// `Ok(())` when the input is exhausted or the downstream pipe closes.
///
/// # Errors
/// Propagates the first error from `lines` (after writing the lines before
/// it), write I/O errors, and any error returned by `process`.
fn process_lines_parallel<S, F, I, W>(
    threads: usize,
    states: &mut [S],
    process: F,
    mut lines: I,
    writer: &mut W,
) -> Result<(), Box<dyn Error>>
where
    S: Send,
    F: Fn(&str, &mut S, &mut String) -> Result<(), LitseaError> + Sync,
    I: Iterator<Item = io::Result<String>>,
    W: Write,
{
    debug_assert_eq!(states.len(), threads);
    let mut chunk: Vec<String> = Vec::with_capacity(PARALLEL_CHUNK_LINES);
    loop {
        chunk.clear();
        let mut read_error = None;
        for line in lines.by_ref().take(PARALLEL_CHUNK_LINES) {
            match line {
                Ok(line) => chunk.push(line),
                Err(e) => {
                    read_error = Some(e);
                    break;
                }
            }
        }
        if chunk.is_empty() {
            return match read_error {
                Some(e) => Err(e.into()),
                None => Ok(()),
            };
        }
        let slice_len = chunk.len().div_ceil(threads);
        let outputs: Result<Vec<String>, LitseaError> = std::thread::scope(|scope| {
            let handles: Vec<_> = chunk
                .chunks(slice_len)
                .zip(states.iter_mut())
                .map(|(slice, state)| {
                    let process = &process;
                    scope.spawn(move || {
                        let mut out = String::new();
                        for raw in slice {
                            let line = raw.trim();
                            if line.is_empty() {
                                continue;
                            }
                            process(line, state, &mut out)?;
                            out.push('\n');
                        }
                        Ok(out)
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|handle| handle.join().expect("segmentation worker panicked"))
                .collect()
        });
        for out in outputs? {
            match writer.write_all(out.as_bytes()) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::BrokenPipe => return Ok(()),
                Err(e) => return Err(e.into()),
            }
        }
        if let Some(e) = read_error {
            return Err(e.into());
        }
    }
}

/// Segments the sentences of standard input with a model, from a path or a
/// URL. The words are written to standard output, separated by a space, or
/// with `--format tsv` by a tab (issue #358). A POS model gives each its tag
/// too, unless `--no-pos` leaves the tags out. A byte order mark at the start
/// of the input is ignored (issue #281).
///
/// A downstream consumer closing stdout early (broken pipe) terminates the
/// command successfully instead of reporting an error. With `--format tsv`,
/// an input line that still contains a tab once trimmed ends the command
/// with an error after the lines before it are written (see
/// [`segment_input_lines`]).
///
/// # Arguments
/// * `args` - The arguments for the segment command [`SegmentArgs`].
///
/// # Returns
/// Returns a Result indicating success or failure.
pub(crate) async fn segment(args: SegmentArgs) -> Result<(), Box<dyn Error>> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut writer = io::BufWriter::new(stdout.lock());

    let threads = usize::from(args.threads);
    let dictionary = load_user_dictionary(args.user_words.as_deref(), args.user_words_gate)?;
    let tsv = args.format == "tsv";
    // Pick the separator once: one call per line through these pointers,
    // and a constant separator per token (see `push_tokens`).
    let push_plain: PushTokens = if tsv { push_tokens::<'\t'> } else { push_tokens::<' '> };
    let push_tagged: PushTaggedTokens =
        if tsv { push_tagged_tokens::<'\t'> } else { push_tagged_tokens::<' '> };

    let mut segmenter = Segmenter::new(Model::load(&args.model_uri).await?);
    segmenter.set_user_dictionary(dictionary);
    let tagging = segmenter.kind() == ModelKind::Pos && !args.no_pos;
    let process = |line: &str, buf: &mut SegmentBuffer, out: &mut String| {
        if tagging {
            let (ranges, tags) = segmenter.segment_with_pos_into(line, buf)?;
            push_tagged(out, line, ranges, tags);
        } else {
            push_plain(out, line, segmenter.segment_into(line, buf));
        }
        Ok(())
    };
    let lines = segment_input_lines(stdin.lock(), tsv);

    if threads > 1 {
        // Parallel path (#185): one reusable SegmentBuffer per worker (issues
        // #184, #318), so the steady state allocates nothing per line in any
        // worker.
        let mut states: Vec<SegmentBuffer> = (0..threads).map(|_| SegmentBuffer::new()).collect();
        process_lines_parallel(threads, &mut states, process, lines, &mut writer)?;
    } else {
        // Reuse one buffer and one output line across the whole stream
        // (issues #184, #318): after the first few lines the loop allocates
        // nothing per line.
        let mut buf = SegmentBuffer::new();
        let mut out = String::new();
        for line in lines {
            let line = line?;
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            out.clear();
            process(line, &mut buf, &mut out)?;
            if !write_output_line(&mut writer, &out)? {
                return Ok(());
            }
        }
    }

    flush_output(&mut writer)?;
    Ok(())
}
