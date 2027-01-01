//! # LibraryMountain::Binary::Build::Builder::Scheme::ForwardHTTPRequest: local HTTP forwarding
//!
//! ## Contract
//!
//! - `Fn(<URL>, <Request>, <Method>) -> Result<(u16, Vec<u8>, BBTreeMap<String,
//!   String>), String>`: parses host, port and path, drops hop-by-hop headers,
//!   connects over raw TCP on a spawned thread with its own Tokio runtime,
//!   writes the request and body, reads the response, and parses it through
//!   `ParseHTTPResponse`.
//! - `MUST` cap the buffered response at roughly 1 MB and stop early when a
//!   `Content-Length` is satisfied.
//! - Refuses an invalid URL, missing host, runtime/connect/write/read failure
//!   or thread panic (mechanism: `Result` error strings); refuses oversized
//!   responses only by truncating (mechanism: buffer length `break`).
//!
//! ## Limits
//!
//! - Uses raw TCP with the default port 80; does not implement TLS or forward
//!   the URL scheme.
//! - Header values that are not valid text are dropped.
//! - Chunked responses are read until connection close or the size cap.

/// Forwards an HTTP request to a local service over raw TCP on a spawned
/// thread.
///
/// # Errors
///
/// Returns an error string when the URL is invalid, has no host, the Tokio
/// runtime or TCP connection fails, request writing fails, response reading
/// fails, or the worker thread panics.
pub(crate) fn Fn(
	url:&str,

	request:&Request<Vec<u8>>,

	method:Method,
) -> Result<(u16, Vec<u8>, BBTreeMap<String, String>), String> {

	// Parse URL to get host and path
	let parsed_url = M!(url.parse::<http::uri::Uri>()
		|> Context("Invalid URL"))?;

	// Extract host, port, and path as owned strings to satisfy 'static lifetime
	let host = parsed_url.host().ok_or("No host in URL")?.to_string();

	let port = parsed_url.port_u16().unwrap_or(80);

	let path = parsed_url
		.path_and_query()
		.map(|p| p.as_str().to_string())
		.unwrap_or_else(|| "/".to_string());

	let addr = format!("{}:{}", host, port);

	dev_log!("lifecycle", "[Scheme] Connecting to {} at {}", url, addr);

	// Clone request body and headers for use in thread
	let body = request.body().clone();

	let headers:Vec<(String, String)> = request
		.headers()
		.iter()
		.filter_map(|(name, value)| {
			let header_name = name.as_str().to_lowercase();

			let hop_by_hop_headers = [
				"connection",
				"keep-alive",
				"proxy-authenticate",
				"proxy-authorization",
				"te",
				"trailers",
				"transfer-encoding",
				"upgrade",
			];

			if !hop_by_hop_headers.contains(&header_name.as_str()) {
				value
					.to_str()
					.ok()
					.map(|v| (name.as_str().to_string(), v.to_string()))
			} else {
				None
			}
		})
		.collect();

	// Use tokio runtime to make the request

	Hosted::Execution::Spawn::Thread("mountain-forward-http", 0, move || {
		let rt = M!(Hosted::Execution::Runtime::Build(
			Hosted::Execution::Topology::Topology::Maintain().Tokio
		)
			|> Context("Failed to create runtime"))?;

		Hosted::Execution::Runtime::Block_On_Owned(&rt, async {
			// Connect to the service
			let mut stream = M!(TcpStream::connect(&addr).await
				|> Context("Failed to connect"))?;

			// Build HTTP request
			let mut request_str = Hosted::Text::Builder::TextBuilderRow::New();

			request_str.Text(&format!(
				"{} {} HTTP/1.1\r\nHost: {}\r\n",

				method.as_str(),

				path,

				host
			));

			// Add headers
			for (name, value) in &headers {
				request_str.Text(&format!("{}: {}\r\n", name, value));
			}

			// Add Content-Length if there's a body
			if !body.is_empty() {
				request_str
					.Text(&format!("Content-Length: {}\r\n", body.len()));
			}

			request_str.Text("\r\n");

			let request_str = request_str.Finish();

			// Send request
			M!(stream.write_all(request_str.as_bytes()).await
				|> Context("Failed to write request"))?;

			if !body.is_empty() {
				M!(stream.write_all(&body).await
					|> Context("Failed to write body"))?;
			}

			// Read response
			let mut buffer = Vec::new();

			let mut temp_buf = [0u8; 8192];

			loop {
				let n = M!(stream.read(&mut temp_buf).await
					|> Context("Failed to read response"))?;

				if n == 0 {
					break;
				}

				buffer.extend_from_slice(&temp_buf[..n]);

				// Check if we've read the full response (simple check for
				// content-length or end of headers)
				if buffer.len() > 1024 * 1024 {
					// Limit to 1MB
					dev_log!(
						"lifecycle",

						"warn: [Scheme] Response too large, truncating"
					);

					break;
				}

				// Simple heuristic: if we have a full HTTP response with
				// Content-Length, check if we've read
				// everything
				match buffer.windows(4).position(|w| w == b"\r\n\r\n") {
					Some(headers_end) => {
						let headers =
							String::from_utf8_lossy(&buffer[..headers_end]);

						match headers.lines().find(|l| {
							l.to_lowercase().starts_with("content-length:")
						}) {
							Some(cl_line) => {
								match cl_line
									.trim_start_matches("content-length:")
									.trim()
									.parse::<usize>()

								{
									Ok(cl) => {
										if buffer.len()

											>= (headers_end + 4 + cl)

										{
											break;
										}
									},

									Err(_) => {},
								}
							},

							_ => {
								if !headers
									.contains("Transfer-Encoding: chunked")

								{
									// No Content-Length and not chunked, assume
									// complete if connection closes
									continue;
								}
							},
						}
					},

					None => {},
				}
			}

			use tokio::{
				io::{AsyncReadExt, AsyncWriteExt},
				net::TcpStream,
			};

			// Parse response - pass raw bytes so binary bodies (PNG, etc.)
			// are never corrupted by UTF-8 lossy conversion.
			ParseHTTPResponse::Fn(&buffer)
		})
	}).expect("Hosted thread spawn")
	.join()
	.map_err(|e| format!("Thread panicked: {:?}", e))?
}


use tauri::http::{Method, request::Request};

use super::ParseHTTPResponse;

use crate::dev_log;

use bbtree::unsync::BBTreeMap;
