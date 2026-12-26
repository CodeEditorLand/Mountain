//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Cocoon::Request: two-way RPC bridge
//!
//! ## Contract
//!
//! - `Fn(Arguments:Vec<Value>) -> Result<Value, String>`: reads the method
//!   string from slot 0 and the payload from slot 1 (defaulting to `Null`),
//!   waits up to 5 s for `cocoon-main` to connect, then sends a request with a
//!   30 s reply timeout.
//! - Refuses a missing or non-string method in slot 0 with `"cocoon:request
//!   requires method string in slot 0"` (mechanism: `match` on `Option`).
//! - Refuses a failed request with `"cocoon:request <method> failed: <error>"`
//!   using the debug-formatted error (mechanism: `Result` / `map_err`).
//!
//! ## Limits
//!
//! - Does not fail when the 5 s connection wait times out; it proceeds to send
//!   anyway (the wait result is discarded).
//! - Does not interpret the reply payload.

/// Sends the method in slot 0 to `cocoon-main` with slot 1 as payload and
/// returns the reply.
///
/// # Errors
///
/// Returns an error when slot 0 is missing or is not a string, or when the
/// request fails or times out.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	dev_log!("ipc", "cocoon:request method={:?}", Arguments.first());

	match Arguments.first().and_then(|V| V.as_str()).map(|S| S.to_string()) {
		None => {
			Err("cocoon:request requires method string in slot 0".to_string())
		},

		Some(Method) => {
			// Boot-race guard: the renderer can dispatch `cocoon:request`
			// before Cocoon's gRPC handshake completes. 5000 ms
			// chosen because the bundled-electron boot trace shows
			// Cocoon's `Successfully connected` lands ~620 log
			// lines after the workbench's first request.
			let _ =
				crate::Vine::Client::Connection::WaitForClientConnection::Fn(
					"cocoon-main",

					5000,
				)
				.await;

			crate::Vine::Client::Dispatch::SendRequest::Fn(
				"cocoon-main",

				Method.clone(),

				(Arguments)
					.get(1)
					.cloned()
					.unwrap_or(::serde_json::Value::Null),

				30_000,
			)
			.await
			.map_err(|Error| {
				format!("cocoon:request {} failed: {:?}", Method, Error)
			})
		},
	}
}

use serde_json::Value;
