//! # LibraryMountain::Binary::Host::DebugREPL::Serve: serve one client
//!
//! ## Contract
//!
//! - `Fn(<Stream>)`: reads lines until EOF, skips blank lines, answers each
//!   non-empty line through `Answer::Fn` and writes one reply per line.
//!
//! ## Limits
//!
//! - Stops silently on clone or write failure; no read timeout.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;

use super::Answer;

/// Serves one client: reads lines until EOF and writes one reply per non-empty
/// line.
pub(in super::super) fn Fn(mut Stream:TcpStream) {
	let Reader = match Stream.try_clone() {
		Ok(It) => BufReader::new(It),

		Err(_) => return,
	};

	for Line in Reader.lines().map_while(Result::ok) {
		let Trimmed = Line.trim();

		if Trimmed.is_empty() {
			continue;
		}

		let Reply = Answer::Fn(Trimmed);

		if writeln!(Stream, "{Reply}").is_err() {
			return;
		}

		let _ = Stream.flush();
	}
}
