//! # LibraryMountain::Binary::Host::DebugREPL::Serve: serve one client
//!
//! ## Contract
//!
//! - `Fn(<Stream>)`: reads newline-delimited requests until EOF, skips blank
//!   lines, routes HTTP callback requests (first word `POST`/`OPTIONS`/`GET`)
//!   to `Http::Handle` and closes that connection, answers every other
//!   non-empty line through `Answer::Fn` and writes exactly one reply line per
//!   request, in order.
//! - `MUST` bound input: a line longer than `MaxLine` (1 MiB) is drained and
//!   answered with `err {"error":"line exceeds 1048576 bytes; request
//!   discarded","kind":"limit"}` without buffering the whole line (mechanism:
//!   `ReadLine` clears the accumulator and discards until the newline).
//! - Requests are pipelined naturally: each line is answered before the next is
//!   read, so a client may send several lines before reading replies.
//!
//! ## Limits
//!
//! - Stops silently on clone or write failure; no read timeout.
//! - One thread per client (spawned by `Install`); a slow request blocks only
//!   its own client connection.
//! - Invalid UTF-8 is replaced lossily, not rejected.

/// Longest accepted request line, in bytes.
const MaxLine:usize = 1024 * 1024;

/// Serves one client: reads lines until EOF and writes one reply per non-empty
/// line.
pub(in super::super) fn Fn(mut Stream:TcpStream) {

	let Clone = match Stream.try_clone() {
		Ok(It) => It,

		Err(_) => return,
	};

	let mut Reader = BufReader::new(Clone);

	loop {
		match ReadLine(&mut Reader) {
			None => return,

			Some(Err(())) => {
				let Reply = Reply::Err(Reply::Failure::New(
					"limit",

					format!("line exceeds {MaxLine} bytes; request discarded"),
				));

				if writeln!(Stream, "{Reply}").is_err() {
					return;
				}

				let _ = Stream.flush();
			},

			Some(Ok(Bytes)) => {
				let Line = String::from_utf8_lossy(&Bytes);

				let Trimmed = Line.trim();

				if Trimmed.is_empty() {
					continue;
				}

				if Http::Is(Trimmed) {
					let _ = Http::Handle(Stream, &mut Reader, Trimmed);

					return;
				}

				let Reply = Answer::Fn(Trimmed);

				if writeln!(Stream, "{Reply}").is_err() {
					return;
				}

				let _ = Stream.flush();
			},
		}
	}
}

/// Reads one bounded line: `None` at EOF, `Some(Err(()))` when the line
/// exceeded `MaxLine` (already drained), `Some(Ok(bytes))` without the line
/// terminator.
fn ReadLine(Reader:&mut BufReader<TcpStream>) -> Option<Result<Vec<u8>, ()>> {

	let mut Line:Vec<u8> = Vec::new();

	let mut Overflow = false;

	let mut Any = false;

	loop {
		let Available = match Reader.fill_buf() {
			Ok(Bytes) if !Bytes.is_empty() => Bytes,

			_ => {
				return match Any {
					true => {
						Some(match Overflow {
							true => Err(()),

							false => Ok(Line),
						})
					},

					false => None,
				};
			},
		};

		Any = true;

		if let Some(Index) = Available.iter().position(|Each| *Each == b'\n') {
			if !Overflow {
				if Line.len() + Index > MaxLine {
					Overflow = true;
				} else {
					Line.extend_from_slice(&Available[..Index]);
				}
			}

			Reader.consume(Index + 1);

			if Overflow {
				return Some(Err(()));
			}

			if Line.last() == Some(&b'\r') {
				Line.pop();
			}

			return Some(Ok(Line));
		}

		let Count = Available.len();

		if !Overflow {
			if Line.len() + Count > MaxLine {
				Overflow = true;

				Line.clear();
			} else {
				Line.extend_from_slice(Available);
			}
		}

		Reader.consume(Count);
	}
}

use std::{
	io::{BufRead, BufReader, Write},
	net::TcpStream,
};

use super::{Answer, Http, Reply};
