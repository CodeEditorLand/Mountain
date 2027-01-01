//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Cocoon::Notify: one-way bridge
//!
//! ## Contract
//!
//! - `Fn(Arguments:Vec<Value>) -> Result<Value, String>`: reads the method
//!   string from slot 0 and the payload from slot 1 (defaulting to `Null`),
//!   awaits a fire-and-forget `cocoon-main` notification, and returns
//!   `Value::Null`.
//! - `MUST` return `Ok(Value::Null)` even when the send fails; the failure is
//!   logged (mechanism: `match` on the send `Result`).
//! - Refuses a missing or non-string method in slot 0 with `"cocoon:notify
//!   requires method string in slot 0"` (mechanism: `match` on `Option`).
//!
//! ## Limits
//!
//! - Does not await a reply or report send failures to the caller.
//! - Does not validate the payload shape for a particular method.

/// Sends the method in slot 0 to `cocoon-main` with slot 1 as payload and
/// returns `Value::Null`.
///
/// # Errors
///
/// Returns an error when slot 0 is missing or is not a string; send failures
/// are logged only.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	dev_log!("ipc", "cocoon:notify method={:?}", Arguments.first());

	match Arguments.first().and_then(|V| V.as_str()).map(|S| S.to_string()) {
		None => {
			Err("cocoon:notify requires method string in slot 0".to_string())
		},

		Some(Method) => {
			match Vine::Client::Dispatch::SendNotification::Fn(
				"cocoon-main".to_string(),

				Method.clone(),

				(Arguments)
					.get(1)
					.cloned()
					.unwrap_or(::serde_json::Value::Null),
			)
			.await
			{
				Err(Error) => {
					dev_log!(
						"ipc",

						"warn: [cocoon:notify] {} failed: {:?}",

						Method,

						Error
					);
				},

				Ok(_) => {},
			}

			Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Cocoon:Notify",
				),
			)
		},
	}
}

use serde_json::Value;
