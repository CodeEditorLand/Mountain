//! # LibraryMountain::Binary::Host::SingleInstance::Forward::Send: forward argv to the primary
//!
//! ## Contract
//!
//! - `Fn(<Port>, <Token>, <Args>) -> Result<(),
//!   SendFailure::ForwardSendFailure>`: connects to `127.0.0.1:<Port>` with a
//!   750 ms timeout, writes one JSON line `{ args, token }`, and awaits a `{
//!   "ok": true }` reply; maps failures to `Stale` or `Busy` as documented.
//! - `Fn_With_Wait(<Port>, <Token>, <Args>, <WaitMarker>) -> Result<(),
//!   SendFailure::Enum>`: `Fn` plus the optional `waitMarker` path the primary
//!   deletes when the opened window closes; `None` sends the same `{ args,
//!   token }` line.
//!
//! ## Limits
//!
//! - Loopback only; bounded read/write timeouts; non-Unicode args are lossy.

/// Sends forwarded arguments to the primary and waits for its acknowledgement.
pub fn Fn(Port: u16, Token: &str, Args: &[String]) -> Result<(), SendFailure> {
	Fn_With_Wait(Port, Token, Args, None)
}

/// Sends forwarded arguments plus the optional `--Wait` marker the primary
/// deletes when the opened window closes.
pub fn Fn_With_Wait(
	Port: u16,

	Token: &str,

	Args: &[String],

	WaitMarker: Option<&std::path::Path>,
) -> Result<(), SendFailure> {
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

	let Request = match WaitMarker {
		Some(Marker) => {
			json!({
				"args": Args,
				"token": Token,
				"waitMarker": Marker.to_string_lossy(),
			})
		},

		None => json!({ "args": Args, "token": Token }),
	};

	Stream
		.write_all(format!("{}\n", Request).as_bytes())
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
			match Hosted::Boundary::Decode::Fn(
				Response.trim(),
				&Hosted::Boundary::Limit::Default(),
			) {
				Ok(Value)
					if M!(Value |> Key("ok") |> Flagged) == Some(true) =>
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

use std::{
	io::{BufRead, BufReader, Write},
	net::{SocketAddr, TcpStream},
	time::Duration,
};

use serde_json::json;

use super::SendFailure::ForwardSendFailure as SendFailure;
