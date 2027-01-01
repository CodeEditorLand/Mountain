//! # LibraryMountain::Binary::Build::Builder::Scheme::ParseHTTPResponse: raw HTTP response parser
//!
//! ## Contract
//!
//! - `Fn(<Response>) -> Result<(u16, Vec<u8>, BBTreeMap<String, String>),
//!   String>`: splits raw HTTP bytes at `\r\n\r\n`, parses the status code,
//!   decodes headers as UTF-8 with lowercased names and trimmed values, and
//!   keeps the body as raw bytes.
//! - Refuses a missing separator, non-UTF-8 headers, a missing status line or a
//!   non-numeric status code (mechanism: `Result` error strings).
//!
//! ## Limits
//!
//! - Header lines without `:` are ignored.
//! - Does not decode chunked transfer encoding or validate header syntax.

/// Parses a raw HTTP response into `(status, body, headers)`.
///
/// Operates on raw bytes so binary bodies (PNG, JPEG, WASM, etc.) are never
/// corrupted by UTF-8 lossy conversion; only the headers portion is decoded
/// as UTF-8.
///
/// # Errors
///
/// Returns an error string when the `\r\n\r\n` separator is missing, the
/// headers are not valid UTF-8, the status line is missing, or the status
/// code is not numeric.
pub(crate) fn Fn(
	response:&[u8],
) -> Result<(u16, Vec<u8>, BBTreeMap<String, String>), String> {

	let headers_end = response
		.windows(4)
		.position(|w| w == b"\r\n\r\n")
		.ok_or("Invalid HTTP response: no headers/body separator")?;

	let headers_str = M!(std::str::from_utf8(&response[..headers_end])
		|> Context("Invalid UTF-8 in HTTP headers"))?;

	let body = response[headers_end + 4..].to_vec();

	// Parse status line
	let mut lines = headers_str.lines();

	let status_line =
		lines.next().ok_or("Invalid HTTP response: no status line")?;

	// Parse status code (e.g., "HTTP/1.1 200 OK" -> 200)
	let status = status_line
		.split_whitespace()
		.nth(1)
		.and_then(|s| s.parse::<u16>().ok())
		.ok_or_else(|| format!("Invalid status line: {}", status_line))?;

	// Parse headers
	let mut headers = BBTreeMap::new();

	for line in lines {
		match line.split_once(':') {
			Some((name, value)) => {
				headers.insert(
					name.trim().to_lowercase(),

					value.trim().to_string(),
				);
			},

			_ => {},
		}
	}

	Ok((status, body, headers))
}

use bbtree::unsync::BBTreeMap;
