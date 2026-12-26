//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Port::IsPortFree: loopback port probe
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: returns whether
//!   `127.0.0.1:<Port>` accepts a TCP bind, where the nativeHost proxy prepends
//!   `windowId` so `Port` is argument 1 (falling back to argument 0 for direct
//!   calls), truncated to `u16`.
//! - `MUST` bind on `127.0.0.1` only (mechanism: `SocketAddr::from(([127, 0, 0,
//!   1], Port))`).
//! - Refuses port `0` or a missing/non-integer argument when ... returns
//!   `false` without binding (mechanism: early `if Port == 0` return).
//!
//! ## Limits
//!
//! - Truncates argument 0 to `u16`; values above 65535 wrap.
//! - Does not test UDP, IPv6 or external reachability.
//! - Drops the listener immediately, so `true` is not a reservation.
//! - Always `Ok`, never `Err`.

/// Reports whether a loopback TCP port can be bound.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let Offset = match Arguments.len() >= 2 {
		true => 1,

		false => 0,
	};

	let Port = Arguments
		.get(Offset)
		.and_then(::serde_json::Value::as_u64)
		.unwrap_or(0) as u16;

	if Port == 0 {
		Ok(json!(false))
	} else {
		Ok(json!(
			tokio::net::TcpListener::bind(std::net::SocketAddr::from((
				[127, 0, 0, 1],

				Port,
			)))
			.await
			.is_ok()
		))
	}
}

use serde_json::{Value, json};
