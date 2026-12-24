//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Port::FindFreePort: free loopback port scan
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: scans 100 ports
//!   starting at argument 0 (default `9000`, truncated to `u16`) on `127.0.0.1`
//!   and returns the first port whose `TcpListener::bind` succeeds, or `0` when
//!   none does.
//! - `MUST` return `0` when the range is exhausted (mechanism: loop falls
//!   through to `Ok(json!(0))`).
//! - Refuses a port whose bind fails when ... the scan continues to the next
//!   port (mechanism: `if` on `is_ok()`).
//!
//! ## Limits
//!
//! - Truncates argument 0 to `u16`; does not guard `StartPort + 100` against
//!   `u16` overflow (panics in debug builds when `StartPort > 65435`).
//! - Drops each listener immediately, so the returned port is not reserved.
//! - A successful bind of port `0` is indistinguishable from the exhausted
//!   sentinel.
//! - Always `Ok`, never `Err`.

use serde_json::{Value, json};

/// Finds the first bindable port in a 100-port loopback range, or `0`.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let StartPort = (Arguments)
		.get(0)
		.and_then(::serde_json::Value::as_u64)
		.unwrap_or(9000) as u16;

	for Port in StartPort..StartPort + 100 {
		if std::net::TcpListener::bind(("127.0.0.1", Port)).is_ok() {
			return Ok(json!(Port));
		}
	}

	Ok(json!(0))
}
