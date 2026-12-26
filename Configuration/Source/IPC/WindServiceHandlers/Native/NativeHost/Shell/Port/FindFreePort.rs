//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Port::FindFreePort: free loopback port scan
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: the nativeHost proxy
//!   prepends `windowId`, so the start port is argument 1 (falling back to
//!   argument 0 for direct calls). Scans `giveUpAfter` ports (argument 2,
//!   default 100) at `stride` intervals (argument 4, default 1) starting at the
//!   start port (default `9000`, clamped to `u16`) on `127.0.0.1` and returns
//!   the first port whose `TcpListener::bind` succeeds, or `0` when none does.
//! - `MUST` return `0` when the range is exhausted (mechanism: loop falls
//!   through to `Ok(json!(0))`).
//! - Refuses a port whose bind fails when ... the scan continues to the next
//!   port (mechanism: `if` on `is_ok()`).
//!
//! ## Limits
//!
//! - Clamps the scan to the `u16` port range; does not reserve the returned
//!   port after the probe listener is dropped.
//! - Drops each listener immediately, so the returned port is not reserved.
//! - A successful bind of port `0` is indistinguishable from the exhausted
//!   sentinel.
//! - Always `Ok`, never `Err`.

/// Finds the first bindable port in the requested loopback scan, or `0`.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	// The workbench native-host proxy prepends `windowId`; direct callers that
	// omit it keep the old argument-0 shape.
	let Offset = match Arguments.len() >= 2 {
		true => 1,

		false => 0,
	};

	let StartPort = Arguments
		.get(Offset)
		.and_then(::serde_json::Value::as_u64)
		.unwrap_or(9000)
		.min(u16::MAX as u64) as u32;

	let GiveUpAfter = Arguments
		.get(Offset + 1)
		.and_then(::serde_json::Value::as_u64)
		.unwrap_or(100)
		.clamp(1, 1000) as u32;

	let Stride = Arguments
		.get(Offset + 3)
		.and_then(::serde_json::Value::as_u64)
		.unwrap_or(1)
		.max(1) as u32;

	for Attempt in 0..GiveUpAfter {
		let Port = StartPort.saturating_add(Attempt.saturating_mul(Stride));

		if Port > u16::MAX as u32 {
			break;
		}

		if std::net::TcpListener::bind(("127.0.0.1", Port as u16)).is_ok() {
			return Ok(json!(Port));
		}
	}

	Ok(json!(0))
}

use serde_json::{Value, json};
