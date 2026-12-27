//! Reading the bytes of a model from a path or a URL, for
//! [`Model::load`](crate::Model::load).

use std::str::FromStr;

use crate::error::{LitseaError, Result};

/// URI scheme for loading models.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ModelScheme {
    /// HTTP scheme for remote model loading.
    Http,
    /// HTTPS scheme for secure remote model loading.
    Https,
    /// Local file system scheme.
    File,
}

impl FromStr for ModelScheme {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "http" => Ok(ModelScheme::Http),
            "https" => Ok(ModelScheme::Https),
            "file" => Ok(ModelScheme::File),
            _ => Err(format!("Invalid model scheme: {}", s)),
        }
    }
}

/// Reads the raw bytes of a model from a URI.
///
/// Supported URI forms:
/// - a plain filesystem path (not supported on wasm32)
/// - `file://<path>` (not supported on wasm32)
/// - `http://` / `https://` URLs (requires the `remote_model` feature)
///
/// # Arguments
/// * `uri` - The model URI: a filesystem path, a `file://` path, or an
///   `http(s)://` URL.
///
/// # Returns
/// The raw model bytes.
///
/// # Errors
/// Returns [`LitseaError::InvalidInput`] for an unknown URI scheme,
/// [`LitseaError::Unsupported`] when the scheme is unavailable in this build
/// or environment (`http(s)://` without the `remote_model` feature, or any
/// filesystem path on wasm32), an I/O error if a local file cannot be read,
/// or `LitseaError::Download` if a remote fetch fails.
pub(crate) async fn read_model_bytes(uri: &str) -> Result<Vec<u8>> {
    let Some((scheme_str, rest)) = uri.split_once("://") else {
        return read_file_bytes(uri);
    };

    let scheme = ModelScheme::from_str(scheme_str).map_err(LitseaError::InvalidInput)?;

    match scheme {
        ModelScheme::Http | ModelScheme::Https => {
            #[cfg(all(not(feature = "remote_model"), not(target_arch = "wasm32")))]
            {
                Err(LitseaError::Unsupported(
                    "http:// and https:// scheme is not supported in this build. Use file:// URLs.",
                ))
            }
            // wasm32 has no filesystem either, so `file://` is no way out.
            #[cfg(all(not(feature = "remote_model"), target_arch = "wasm32"))]
            {
                Err(LitseaError::Unsupported(
                    "http:// and https:// scheme is not supported in this build. \
                     Load the model from its bytes with `Model::from_bytes`.",
                ))
            }
            #[cfg(feature = "remote_model")]
            {
                download(uri, MAX_MODEL_BYTES).await
            }
        }
        ModelScheme::File => read_file_bytes(rest),
    }
}

/// Reads a model from the local filesystem.
#[cfg(not(target_arch = "wasm32"))]
fn read_file_bytes(path: &str) -> Result<Vec<u8>> {
    Ok(std::fs::read(path)?)
}

/// Local filesystem access is unavailable on wasm32.
///
/// The error points to loading from bytes rather than to `http(s)://`
/// URLs: litsea-wasm builds without the `remote_model` feature (see its
/// `Cargo.toml`), and the bytes work in every build.
#[cfg(target_arch = "wasm32")]
fn read_file_bytes(_path: &str) -> Result<Vec<u8>> {
    Err(LitseaError::Unsupported(
        "File system access is not supported in WASM environment. \
         Load the model from its bytes with `Model::from_bytes`.",
    ))
}

/// Maximum accepted size of a remotely downloaded model (256 MiB).
///
/// The largest bundled model is ~16 MB; the cap is a generous safety bound
/// that prevents a misconfigured or malicious URL from buffering an
/// unbounded body in memory.
#[cfg(feature = "remote_model")]
const MAX_MODEL_BYTES: u64 = 256 * 1024 * 1024;

/// Downloads a model over HTTP(S).
///
/// The request uses a 10-second connect timeout and a 60-second overall
/// timeout. A response that states more than `max_bytes` is rejected before
/// its body is read, and one that states no size as soon as more than
/// `max_bytes` have arrived (#510). A body shorter than the advertised
/// `Content-Length` is reported as an incomplete download.
///
/// # Arguments
/// * `url` - The `http(s)://` URL of the model.
/// * `max_bytes` - The largest size to accept, [`MAX_MODEL_BYTES`] outside
///   the tests.
///
/// # Returns
/// The body of the response.
///
/// # Errors
/// Returns [`LitseaError::Download`] if the request fails, the status is not
/// a success, or the body is too large or incomplete.
#[cfg(feature = "remote_model")]
async fn download(url: &str, max_bytes: u64) -> Result<Vec<u8>> {
    use std::time::Duration;

    let client = reqwest::Client::builder()
        .user_agent(format!("Litsea/{}", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| LitseaError::Download(format!("failed to create HTTP client: {}", e)))?;

    let mut resp =
        client.get(url).send().await.map_err(|e| LitseaError::Download(e.to_string()))?;

    if !resp.status().is_success() {
        return Err(LitseaError::Download(format!("HTTP {}", resp.status())));
    }

    let expected_len = resp.content_length();
    if let Some(len) = expected_len {
        if len > max_bytes {
            return Err(LitseaError::Download(format!(
                "model size {} bytes exceeds the maximum of {} bytes",
                len, max_bytes
            )));
        }
    }

    // The buffer grows with what arrives: `Content-Length` is only a claim, and
    // a chunked response does not even make one. Returning drops the response,
    // which closes the connection.
    let mut content = Vec::new();
    while let Some(chunk) = resp
        .chunk()
        .await
        .map_err(|e| LitseaError::Download(e.with_url(resp.url().clone()).to_string()))?
    {
        if (content.len() + chunk.len()) as u64 > max_bytes {
            return Err(LitseaError::Download(format!(
                "model size exceeds the maximum of {} bytes",
                max_bytes
            )));
        }
        content.extend_from_slice(&chunk);
    }

    if let Some(len) = expected_len {
        if content.len() as u64 != len {
            return Err(LitseaError::Download(format!(
                "incomplete download: received {} of {} bytes",
                content.len(),
                len
            )));
        }
    }

    Ok(content)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    use std::io::Write;

    use tempfile::NamedTempFile;

    #[test]
    fn test_model_scheme_from_str() {
        assert!(matches!("http".parse::<ModelScheme>(), Ok(ModelScheme::Http)));
        assert!(matches!("https".parse::<ModelScheme>(), Ok(ModelScheme::Https)));
        assert!(matches!("file".parse::<ModelScheme>(), Ok(ModelScheme::File)));
        assert!("ftp".parse::<ModelScheme>().is_err());
        assert!("".parse::<ModelScheme>().is_err());
    }

    #[tokio::test]
    async fn test_read_plain_path() -> Result<()> {
        let mut file = NamedTempFile::new()?;
        write!(file, "feat1\t0.5")?;
        file.as_file().sync_all()?;

        let bytes = read_model_bytes(file.path().to_str().unwrap()).await?;
        assert_eq!(bytes, b"feat1\t0.5");
        Ok(())
    }

    #[tokio::test]
    async fn test_read_file_scheme() -> Result<()> {
        let mut file = NamedTempFile::new()?;
        write!(file, "feat1\t0.5")?;
        file.as_file().sync_all()?;

        let uri = format!("file://{}", file.path().to_str().unwrap());
        let bytes = read_model_bytes(&uri).await?;
        assert_eq!(bytes, b"feat1\t0.5");
        Ok(())
    }

    #[tokio::test]
    async fn test_read_invalid_scheme() {
        let result = read_model_bytes("ftp://example.com/model").await;
        assert!(matches!(result, Err(LitseaError::InvalidInput(_))));
    }

    #[tokio::test]
    async fn test_read_missing_file() {
        let result = read_model_bytes("/nonexistent/path/to.model").await;
        assert!(matches!(result, Err(LitseaError::Io(_))));
    }

    #[cfg(feature = "remote_model")]
    mod download_tests {
        use super::*;

        use std::io::Read as _;
        use std::net::TcpListener;

        /// Serves one raw HTTP response on a random local port and returns
        /// the port. The server thread exits after the first connection.
        fn serve_once(response: &'static [u8]) -> u16 {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
            let port = listener.local_addr().expect("local_addr").port();
            std::thread::spawn(move || {
                if let Ok((mut stream, _)) = listener.accept() {
                    // Read the request headers (best effort) before replying.
                    let mut buf = [0u8; 4096];
                    let _ = stream.read(&mut buf);
                    let _ = stream.write_all(response);
                }
            });
            port
        }

        #[tokio::test]
        async fn test_download_success() {
            let port = serve_once(
                b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello",
            );
            let bytes = read_model_bytes(&format!("http://127.0.0.1:{}/model", port))
                .await
                .expect("download should succeed");
            assert_eq!(bytes, b"hello");
        }

        #[tokio::test]
        async fn test_download_non_success_status() {
            let port = serve_once(
                b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            );
            let result = read_model_bytes(&format!("http://127.0.0.1:{}/model", port)).await;
            assert!(
                matches!(result, Err(LitseaError::Download(ref msg)) if msg.contains("404")),
                "expected an HTTP 404 download error, got {:?}",
                result
            );
        }

        #[tokio::test]
        async fn test_download_rejects_oversized_content_length() {
            // #101: an advertised size beyond the cap must be rejected before
            // the body is read (the stub closes without sending a body).
            let port = serve_once(
                b"HTTP/1.1 200 OK\r\nContent-Length: 999999999999\r\nConnection: close\r\n\r\n",
            );
            let result = read_model_bytes(&format!("http://127.0.0.1:{}/model", port)).await;
            assert!(
                matches!(result, Err(LitseaError::Download(ref msg)) if msg.contains("exceeds")),
                "expected a size-cap download error, got {:?}",
                result
            );
        }

        /// The heads of the two responses that state no size: a chunked body,
        /// and one that ends with the connection.
        const HEADS_WITHOUT_LENGTH: [(&str, bool); 2] = [
            (
                "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n",
                true,
            ),
            ("HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n", false),
        ];

        /// Serves up to `pieces` pieces of `piece_len` zeros without stating
        /// a size, and returns the port and a handle to the number of pieces
        /// that were sent before the client hung up.
        fn serve_without_length(
            (head, chunked): (&'static str, bool),
            piece_len: usize,
            pieces: usize,
        ) -> (u16, std::thread::JoinHandle<usize>) {
            let mut piece = vec![0u8; piece_len];
            let mut end: &[u8] = b"";
            if chunked {
                piece = [format!("{:x}\r\n", piece_len).as_bytes(), &piece, b"\r\n"].concat();
                end = b"0\r\n\r\n";
            }
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
            let port = listener.local_addr().expect("local_addr").port();
            let server = std::thread::spawn(move || {
                let (mut stream, _) = listener.accept().expect("accept");
                // A client that keeps the connection but stops reading must
                // not block the test.
                stream.set_write_timeout(Some(std::time::Duration::from_secs(10))).unwrap();
                let mut buf = [0u8; 4096];
                let _ = stream.read(&mut buf);
                let _ = stream.write_all(head.as_bytes());
                let sent = (0..pieces).take_while(|_| stream.write_all(&piece).is_ok()).count();
                let _ = stream.write_all(end);
                sent
            });
            (port, server)
        }

        /// Runs `download` to its end, with the connection closed when it
        /// returns.
        fn download_blocking(port: u16, max_bytes: u64) -> Result<Vec<u8>> {
            let runtime = tokio::runtime::Runtime::new().expect("runtime");
            runtime.block_on(download(&format!("http://127.0.0.1:{}/model", port), max_bytes))
        }

        #[test]
        fn test_download_stops_at_the_limit_without_a_content_length() {
            // #510: the size was compared after the whole body had arrived.
            const PIECE: usize = 64 * 1024;
            // Far more than the limit and what the sockets buffer (64 MiB).
            const PIECES: usize = 1024;
            for head in HEADS_WITHOUT_LENGTH {
                let (port, server) = serve_without_length(head, PIECE, PIECES);
                let result = download_blocking(port, 1024 * 1024);
                let sent = server.join().expect("server");
                assert!(
                    matches!(
                        result,
                        Err(LitseaError::Download(ref msg))
                            if msg == "model size exceeds the maximum of 1048576 bytes"
                    ),
                    "{:?}: expected a size-cap download error, got {:?}",
                    head,
                    result.map(|bytes| bytes.len())
                );
                assert!(sent < PIECES, "{:?}: the client read the whole body", head);
            }
        }

        #[test]
        fn test_download_accepts_a_body_of_exactly_the_limit() {
            for head in HEADS_WITHOUT_LENGTH {
                for (max_bytes, accepted) in [(3000, true), (2999, false)] {
                    let (port, server) = serve_without_length(head, 1000, 3);
                    let result = download_blocking(port, max_bytes);
                    server.join().expect("server");
                    assert_eq!(
                        result.as_ref().map(Vec::len).ok(),
                        accepted.then_some(3000),
                        "{:?}, limit {}: {:?}",
                        head,
                        max_bytes,
                        result
                    );
                }
            }
        }

        #[tokio::test]
        async fn test_download_rejects_a_body_that_ends_too_early() {
            for response in [
                &b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\nConnection: close\r\n\r\nhello"[..],
                b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n",
            ] {
                let url = format!("http://127.0.0.1:{}/model", serve_once(response));
                let result = read_model_bytes(&url).await;
                assert!(
                    matches!(result, Err(LitseaError::Download(ref msg)) if msg.contains(&url)),
                    "expected a download error that names the URL, got {:?}",
                    result
                );
            }
        }
    }
}
