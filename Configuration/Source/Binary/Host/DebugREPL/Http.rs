//! # LibraryMountain::Binary::Host::DebugREPL::Http: localhost result callback for `eval`
//!
//! ## Contract
//!
//! - `Is::Fn(<Line>) -> bool`: true when the first request line is an HTTP
//!   `POST`, `OPTIONS` or `GET` (the WebView callback), not a REPL form.
//! - `Handle::Fn(<Stream>, <Reader>, <FirstLine>)`: answers the callback:
//!   reads headers and the `Content-Length` body (cap `MaxBody` = 8 MiB),
//!   decodes `{ok, value?, undefined?, error?}` and calls
//!   `Callbacks::Complete` for `/__repl__/result/<id>`, then writes a
//!   CORS-enabled HTTP response and closes the connection.
//! - `GET` answers 405, an unknown path answers 404, an over-cap body answers
//!   413 (mechanism: explicit status strings in `Respond`).
//!
//! ## Limits
//!
//! - Binds no extra port: the callback shares the REPL listener, so only
//!   local processes can reach it (same trust boundary as the REPL itself).
//! - CORS is `Access-Control-Allow-Origin: *` because the workbench origin is
//!   a random `http://localhost:<port>`; the body is never trusted beyond
//!   JSON decoding for a pending id.

/// How large a callback body may be.
const MaxBody:usize = 8 * 1024 * 1024;

/// True when the first line is an HTTP callback request, not a REPL form.
pub fn Is(Line:&str) -> bool {
	Line.starts_with("POST ")
		|| Line.starts_with("OPTIONS ")
		|| Line.starts_with("GET ")
}

/// Handles one HTTP callback request on the REPL listener.
pub fn Handle(
	mut Stream:TcpStream,
	Reader:&mut BufReader<TcpStream>,
	FirstLine:&str,
) -> std::io::Result<()> {
	let mut Parts = FirstLine.split_whitespace();

	let Method = Parts.next().unwrap_or("");

	let Target = Parts.next().unwrap_or("");

	let Path = Target.split('?').next().unwrap_or("");

	let mut ContentLength:usize = 0;

	let mut TooLarge = false;

	loop {
		let mut Header = String::new();

		let Read = Reader.read_line(&mut Header)?;

		if Read == 0 {
			break;
		}

		let Header = Header.trim();

		if Header.is_empty() {
			break;
		}

		if let Some((Name, Value)) = Header.split_once(':') {
			if Name.trim().eq_ignore_ascii_case("content-length") {
				match Value.trim().parse::<usize>() {
					Ok(Count) if Count <= MaxBody => ContentLength = Count,

					_ => TooLarge = true,
				}
			}
		}
	}

	if Method == "OPTIONS" {
		return Respond(&mut Stream, "204 No Content");
	}

	if Method != "POST" {
		return Respond(&mut Stream, "405 Method Not Allowed");
	}

	let Id = match Path
		.strip_prefix("/__repl__/result/")
		.and_then(|Rest| Rest.parse::<u64>().ok())
	{
		Some(Id) => Id,

		None => return Respond(&mut Stream, "404 Not Found"),
	};

	if TooLarge {
		return Respond(&mut Stream, "413 Payload Too Large");
	}

	let mut Body = vec![0u8; ContentLength];

	Reader.read_exact(&mut Body)?;

	let Outcome = match serde_json::from_slice::<Value>(&Body) {
		Ok(Parsed) => {
			match Parsed.get("ok").and_then(Value::as_bool) {
				Some(true) => Ok((
					Parsed.get("value").cloned().unwrap_or(Value::Null),
					Parsed.get("undefined").and_then(Value::as_bool).unwrap_or(false),
				)),

				_ => Err(Parsed
					.get("error")
					.and_then(Value::as_str)
					.unwrap_or("eval failed (the page posted no error text)")
					.to_string()),
			}
		},

		Err(Error) => Err(format!("callback body is not JSON: {Error}")),
	};

	super::Callbacks::Complete(Id, Outcome);

	Respond(&mut Stream, "204 No Content")
}

/// Writes one CORS-enabled, bodyless HTTP response and flushes it.
fn Respond(Stream:&mut TcpStream, Status:&str) -> std::io::Result<()> {
	let Reply = format!(
		"HTTP/1.1 {Status}\r\n\
		 Access-Control-Allow-Origin: *\r\n\
		 Access-Control-Allow-Methods: POST, OPTIONS\r\n\
		 Access-Control-Allow-Headers: content-type\r\n\
		 Access-Control-Max-Age: 60\r\n\
		 Content-Length: 0\r\n\
		 Connection: close\r\n\
		 \r\n"
	);

	Stream.write_all(Reply.as_bytes())?;

	Stream.flush()
}

use std::{
	io::{BufRead, BufReader, Read, Write},
	net::TcpStream,
};

use serde_json::Value;
