//! # LibraryMountain::Test::ReplSmoke::Support::Connection: one line-based REPL client
//!
//! ## Contract
//!
//! - `Connection::New(<Stream>) -> Option<Connection>`: wraps a connected
//!   stream with a buffered reader and a cloned writer, so pipelined replies
//!   are never lost between calls.
//! - `Ask(<Line>) -> String`: writes one request line (`\n`-terminated) and
//!   reads exactly one reply line, with the trailing CR/LF stripped.
//! - `Ask_Many(<Lines>) -> Vec<String>`: writes every line in one write, then
//!   reads one reply per non-blank line, in order. Blank lines are ignored by
//!   the server and produce no reply.
//! - Panics with the cause when the write fails, the peer closes the connection
//!   (EOF) or a reply does not arrive within the stream timeout.
//!
//! ## Limits
//!
//! - One reply per line; multi-line or unsolicited output would desynchronise
//!   the stream, which is exactly what the pipeline and blank-line tests guard
//!   against.
//! - No request ids, no retries, no reconnection.

/// One connected DebugREPL client: buffered reader plus cloned writer.
pub struct Connection {
	Reader: BufReader<TcpStream>,

	Writer: TcpStream,
}

impl Connection {
	/// Wraps a connected stream; `None` when the stream cannot be cloned.
	pub fn New(Stream: TcpStream) -> Option<Self> {
		let Writer = Stream.try_clone().ok()?;

		Some(Self { Reader: BufReader::new(Stream), Writer })
	}

	/// Sends one request line and reads exactly one reply line.
	pub fn Ask(&mut self, Line: &str) -> String {
		self.Write(&format!("{Line}\n"));

		self.Read()
	}

	/// Sends all lines in one write and reads one reply per non-blank line.
	pub fn Ask_Many(&mut self, Lines: &[&str]) -> Vec<String> {
		let mut Payload = String::new();

		let mut Expected = 0usize;

		for Line in Lines {
			Payload.push_str(Line);

			Payload.push('\n');

			if !Line.trim().is_empty() {
				Expected += 1;
			}
		}

		self.Write(&Payload);

		(0..Expected).map(|_| self.Read()).collect()
	}

	fn Write(&mut self, Payload: &str) {
		self.Writer
			.write_all(Payload.as_bytes())
			.expect("DebugREPL write failed");

		self.Writer.flush().expect("DebugREPL flush failed");
	}

	fn Read(&mut self) -> String {
		let mut Reply = String::new();

		match self.Reader.read_line(&mut Reply) {
			Ok(0) => {
				panic!("DebugREPL closed the connection before replying (EOF)")
			},

			Ok(_) => {
				while Reply.ends_with('\n') || Reply.ends_with('\r') {
					Reply.pop();
				}

				Reply
			},

			Err(Cause) => {
				panic!("DebugREPL reply failed or timed out: {Cause}")
			},
		}
	}
}

use std::{
	io::{BufRead, BufReader, Write},
	net::TcpStream,
};
