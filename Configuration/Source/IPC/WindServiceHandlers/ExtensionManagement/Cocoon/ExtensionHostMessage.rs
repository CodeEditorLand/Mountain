//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Cocoon::ExtensionHostMessage: relay
//!
//! ## Contract
//!
//! - `Fn(_ApplicationHandle:AppHandle, Arguments:Vec<Value>) -> Result<Value,
//!   String>`: logs the byte length of `Arguments[0].data`, awaits the
//!   `extensionHostMessage` notification to `cocoon-main` with `Arguments[0]`
//!   as payload, and returns `Value::Null`.
//! - `MUST` await the notification before returning (mechanism: direct
//!   `.await`), so the caller's `MountainIPCInvoke` settles only after Cocoon
//!   accepted the frame. Wind's `AcquireExtensionHostPort` relies on that
//!   completion to keep renderer RPC frames ordered.
//! - `MUST` log notification failures and still return `Ok(Value::Null)`
//!   (mechanism: `match` on the send's `Result`).
//! - Marks `NativeExtensionHostRPC::MarkActive()` before forwarding: a frame
//!   on this wire proves Wind installed the Cocoon-backed native extension-host
//!   RPC relay, so the stock renderer's `MainThread*` implementations own the
//!   ext-host flows (terminal lifecycle/shell notifications included).
//!
//! ## Limits
//!
//! - Ordering across concurrent callers is not guaranteed here; Wind serializes
//!   renderer frames so at most one notification is in flight. The payload is
//!   delivered to Cocoon before the reply, but Cocoon's handling of the frame
//!   is otherwise fire-and-forget.
//! - Does not validate the payload; the logged byte count reads
//!   `Arguments[0].data` and defaults to 0 when absent.
//! - Never returns `Err`.

/// Relays one binary extension-host message to Cocoon as a fire-and-forget
/// notification and returns `Value::Null` unconditionally.
pub async fn Fn(
	_ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	super::NativeExtensionHostRPC::MarkActive();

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

	// The renderer raw relay owns `Arguments`; move the payload into the
	// notification instead of cloning the whole byte array for every frame.
	let Payload = Arguments.into_iter().next().unwrap_or(Value::Null);

	match Vine::Client::Dispatch::SendNotification::Fn(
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

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Cocoon:ExtensionHostMessage",
		),
	)
}

use serde_json::Value;

use tauri::AppHandle;
