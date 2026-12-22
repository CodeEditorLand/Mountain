//! # LibraryMountain::Binary::SingleInstance::Forward: loopback argv hand-off
//!
//! ## Contract
//!
//! - `Send(<Port>, <Token>, <Args>) -> Result<(), SendFailure>`: connects to
//!   the primary's loopback listener with a short timeout, writes one JSON line
//!   `{ token, args }`, and waits for the primary's `{ "ok": true }` reply.
//! - `SendFailure::Stale` means the primary is not listening or rejected the
//!   handshake (connect failure, reset, or `ok: false`): the caller may remove
//!   the stale lockfile. `SendFailure::Busy` means the primary accepted the
//!   connection but did not acknowledge in time: the caller must not replace
//!   its lockfile.
//! - `MUST NOT` block longer than the bounded timeouts below.
//!
//! ## Limits
//!
//! - Loopback only (`127.0.0.1`); the token is the only authentication and is
//!   stored in the per-user lockfile.
//! - Arguments cross as JSON strings, so non-Unicode `OsString` values are
//!   forwarded lossily (via the caller's `Absolutize` conversion).

use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use serde_json::json;

/// Why a forward attempt did not complete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SendFailure {
	/// The primary is not listening (or dropped the connection): the lockfile
	/// is stale and may be replaced.
	Stale,

	/// The primary accepted the connection but did not acknowledge in time:
	/// it is alive, so its lockfile must not be replaced.
	Busy,
}

/// Sends forwarded arguments to the primary and waits for its acknowledgement.
pub fn Send(Port:u16, Token:&str, Args:&[String]) -> Result<(), SendFailure> {
	let Addr = SocketAddr::from(([127, 0, 0, 1], Port));

	let mut Stream =
		TcpStream::connect_timeout(&Addr, Duration::from_millis(750))
			.map_err(|_| SendFailure::Stale)?;

	Stream
		.set_read_timeout(Some(Duration::from_millis(2_000)))
		.map_err(|_| SendFailure::Busy)?;

	Stream
		.set_write_timeout(Some(Duration::from_millis(1_000)))
		.map_err(|_| SendFailure::Busy)?;

	let Payload = json!({ "token": Token, "args": Args });

	let Line = format!("{}\n", Payload);

	Stream
		.write_all(Line.as_bytes())
		.map_err(|_| SendFailure::Stale)?;

	Stream.flush().map_err(|_| SendFailure::Stale)?;

	let Ok(ReaderStream) = Stream.try_clone() else {
		return Err(SendFailure::Busy);
	};

	let mut Reader = BufReader::new(ReaderStream);

	let mut Response = String::new();

	match Reader.read_line(&mut Response) {
		Ok(0) => Err(SendFailure::Busy),

		Ok(_) => {
			match serde_json::from_str::<serde_json::Value>(Response.trim()) {
				Ok(Value)
					if Value.get("ok").and_then(serde_json::Value::as_bool)
						== Some(true) =>
				{
					Ok(())
				},

				Ok(_) => Err(SendFailure::Stale),

				Err(_) => Err(SendFailure::Busy),
			}
		},

		Err(_) => Err(SendFailure::Busy),
	}
}
