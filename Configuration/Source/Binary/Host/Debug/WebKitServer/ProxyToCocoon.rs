//! # LibraryMountain::Binary::Host::Debug::WebKitServer::ProxyToCocoon: Cocoon proxy
//!
//! ## Contract
//!
//! - `Fn(<Method>, <Path>, <Body>) -> (u16, Value)`: forwards one HTTP request
//!   to the Cocoon debug server over loopback; returns `502` with a JSON error
//!   when unreachable or the write/read fails, otherwise `200` with the parsed
//!   JSON body (or `{ "raw": ... }` when parsing fails).
//!
//! ## Limits
//!
//! - 300 ms connect timeout and 5 s read timeout; no TLS.

/// Best-effort forward to the Cocoon DebugServer over loopback.
///
/// Returns `(status, json)`. Returns `502` when Cocoon is unreachable or the
/// write/read fails; otherwise returns `200` with the parsed JSON body (or a
/// `{"raw": ...}` wrapper when parsing fails).
pub(super) fn Fn(method:&str, path:&str, body:&str) -> (u16, Value) {

	let port = DebugServer::CocoonPort();

	let addr = SocketAddr::from(([127, 0, 0, 1], port));

	let mut stream = match TcpStream::connect_timeout(
		&addr,

		Duration::from_millis(300),
	) {
		Ok(s) => s,

		Err(e) => {
			return (
				502,

				json!({"detail":e.to_string(),"error":"cocoon layer unreachable","port":port}),
			);
		},
	};

	let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));

	if stream
		.write_all(
			format!(
				"{} {} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: \
				 application/json\r\nContent-Length: {}\r\nConnection: \
				 close\r\n\r\n{}",
				method,

				path,

				body.len(),

				body
			)
			.as_bytes(),
		)
		.is_err()

	{
		return (502, json!({"error":"cocoon write failed"}));
	}

	let mut buf = String::new();

	if stream.read_to_string(&mut buf).is_err() {
		return (502, json!({"error":"cocoon read failed"}));
	}

	// Split headers/body.
	let body_idx = buf.find("\r\n\r\n").map(|i| i + 4).unwrap_or(buf.len());

	let body_str = &buf[body_idx..];

	use std::net::{SocketAddr, TcpStream};

	(200, {
		let Eliminated:Value = serde_json::from_str(body_str)
			.unwrap_or_else(|_| json!({"raw": body_str}));

		Eliminated
	})
}

use std::{
	io::{Read, Write},
	time::Duration,
};

use serde_json::{Value, json};

use Common::Probe::DebugServer;
