//! # LibraryMountain::Binary::Host::SingleInstance::Listen::Handle: one forwarded connection
//!
//! ## Contract
//!
//! - `Fn(<Stream>, <Token>)`: reads one JSON line with bounded timeouts,
//!   verifies `token`, converts `args` through `DeepLink::Parse::Forwarded::Fn`,
//!   queues targets through `Deliver::Submit::Fn`, requests focus through
//!   `Deliver::RequestFocus::Fn`, and replies `{ "ok": true }`; an invalid
//!   token or malformed line replies `{ "ok": false }`.
//!
//! ## Limits
//!
//! - Sequential handling; read/write errors silently drop the connection.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::time::Duration;

use crate::dev_log;

/// Handles one forwarded connection.
pub(super) fn Fn(mut Stream:TcpStream, TokenValue:&str) {
	let _ = Stream.set_read_timeout(Some(Duration::from_millis(2_000)));

	let _ = Stream.set_write_timeout(Some(Duration::from_millis(1_000)));

	let Ok(ReaderStream) = Stream.try_clone() else {
		return;
	};

	let mut Reader = BufReader::new(ReaderStream);

	let mut Line = String::new();

	if Reader.read_line(&mut Line).is_err() {
		return;
	}

	let Parsed = serde_json::from_str::<serde_json::Value>(Line.trim());

	let Authorized = match &Parsed {
		Ok(Value) => {
			Value
				.get("token")
				.and_then(serde_json::Value::as_str)
				.map(|Each| Each == TokenValue)
				.unwrap_or(false)
		},

		Err(_) => false,
	};

	if !Authorized {
		let _ = Stream.write_all(b"{\"ok\":false}\n");

		let _ = Stream.flush();

		return;
	}

	let Args:Vec<String> = match &Parsed {
		Ok(Value) => {
			Value
				.get("args")
				.and_then(serde_json::Value::as_array)
				.map(|Items| {
					Items
						.iter()
						.filter_map(|Each| Each.as_str().map(str::to_string))
						.collect()
				})
				.unwrap_or_default()
		},

		Err(_) => Vec::new(),
	};

	let Targets = crate::Binary::Host::DeepLink::Parse::Forwarded::Fn(&Args);

	let Count = Targets.len();

	crate::Binary::Host::SingleInstance::Deliver::Submit::Fn(Targets);

	crate::Binary::Host::SingleInstance::Deliver::RequestFocus::Fn();

	let _ = Stream.write_all(b"{\"ok\":true}\n");

	let _ = Stream.flush();

	dev_log!(
		"lifecycle",
		"[SingleInstance] Forwarded {} target(s) to the primary",
		Count
	);
}
