//! # LibraryMountain::Binary::Host::SingleInstance::Forward::Send: forward argv to the primary
//!
//! ## Contract
//!
//! - `Fn(<Port>, <Token>, <Args>) -> Result<(), SendFailure::Enum>`: connects
//!   to `127.0.0.1:<Port>` with a 750 ms timeout, writes one JSON line
//!   `{ args, token }`, and awaits a `{ "ok": true }` reply; maps failures to
//!   `Stale` or `Busy` as documented.
//!
//! ## Limits
//!
//! - Loopback only; bounded read/write timeouts; non-Unicode args are lossy.

use std::{
	io::{BufRead, BufReader, Write},
	net::{SocketAddr, TcpStream},
	time::Duration,
};

use serde_json::json;

use super::SendFailure::Enum as SendFailure;

/// Sends forwarded arguments to the primary and waits for its acknowledgement.
pub fn Fn(Port:u16, Token:&str, Args:&[String]) -> Result<(), SendFailure> {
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

	let Payload = json!({ "args": Args, "token": Token });

	let Line = format!("{}\n", Payload);

	Stream.write_all(Line.as_bytes()).map_err(|_| SendFailure::Stale)?;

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
