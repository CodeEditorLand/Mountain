//! # Mountain::IPC::WindServiceHandlers::NativeHost::FindFreePort
//!
//! ## What this is
//!
//! Wire method `nativeHost:findFreePort`: scans 100 ports from `Arguments[0]`
//! (default 9000) on `127.0.0.1` and returns the first bindable one.
//!
//! ## What it refuses
//!
//! - An exhausted range: returns `0` so callers distinguish it from a genuine
//!   port 0.

use serde_json::{Value, json};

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
