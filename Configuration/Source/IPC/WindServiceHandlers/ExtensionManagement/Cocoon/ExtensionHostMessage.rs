//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Cocoon::ExtensionHostMessage: relay
//!
//! ## Contract
//!
//! - `Fn(_ApplicationHandle:AppHandle, Arguments:Vec<Value>) -> Result<Value,
//!   String>`: logs the byte length of `Arguments[0].data`, spawns a task that
//!   sends the `extensionHostMessage` notification to `cocoon-main` with
//!   `Arguments[0]` as payload, and returns `Value::Null`.
//! - `MUST` return without awaiting the spawned notification (mechanism:
//!   `tokio::spawn`).
//! - `MUST` log notification failures and still return `Ok(Value::Null)`
//!   (mechanism: `match` on the task's `Result`).
//!
//! ## Limits
//!
//! - Does not guarantee delivery, ordering or a reply; the protocol is
//!   fire-and-forget.
//! - Does not validate the payload; the logged byte count reads
//!   `Arguments[0].data` and defaults to 0 when absent.
//! - Never returns `Err`.

/// Relays one binary extension-host message to Cocoon as a fire-and-forget
/// notification and returns `Value::Null` unconditionally.
pub async fn Fn(
	_ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	dev_log!(
		"exthost",

		"cocoon:extensionHostMessage bytes={}",

		M!(Arguments
		|> First
		|> Child("data")
		|> Listed
		|> Map(|A| A.len())
		|> Default)
	);

	let Payload = M!(Arguments |> Key(0) |> Clone |> Null);

	tokio::spawn(async move {
		match crate::Vine::Client::Dispatch::SendNotification::Fn(
			"cocoon-main".to_string(),

			"extensionHostMessage".to_string(),

			Payload,
		)
		.await
		{
			Err(Error) => {
				dev_log!(
					"exthost",

					"cocoon:extensionHostMessage forward failed: {}",

					Error
				);
			},

			Ok(_) => {},
		}
	});

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::Struct::New(
			"Cocoon:ExtensionHostMessage",
		),
	)
}

use serde_json::Value;

use tauri::AppHandle;
