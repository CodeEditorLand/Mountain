//! # LibraryMountain::Binary::Host::Debug::WebKitServer::SendJSON: JSON response writer
//!
//! ## Contract
//!
//! - `Fn(<Stream>, <Status>, <Value>) -> io::Result<()>`: serializes the JSON
//!   value, writes an HTTP/1.1 response with the mapped status text, body and
//!   `Connection: close`, and flushes.
//!
//! ## Limits
//!
//! - Unknown status codes map to `OK`; no keep-alive.

/// Sends a JSON response with the given status code.
pub(super) fn Fn(
	stream:&mut std::net::TcpStream,

	status:u16,

	value:&Value,
) -> io::Result<()> {

	let body = serde_json::to_string(value).map_err(|_| {
		io::Error::new(io::ErrorKind::InvalidInput, "serialization error")
	})?;

	let status_text = match status {
		200 => "OK",

		400 => "Bad Request",

		404 => "Not Found",

		500 => "Internal Server Error",

		502 => "Bad Gateway",

		503 => "Service Unavailable",

		_ => "OK",
	};

	stream.write_all(
		format!(
			"HTTP/1.1 {} {}\r\nContent-Type: \
			 application/json\r\nContent-Length: {}\r\nConnection: \
			 close\r\n\r\n",
			status,

			status_text,

			body.len()
		)
		.as_bytes(),
	)?;

	stream.write_all(body.as_bytes())?;

	stream.flush()?;

	Ok(())
}

use std::io::{self, Write};

use serde_json::Value;
