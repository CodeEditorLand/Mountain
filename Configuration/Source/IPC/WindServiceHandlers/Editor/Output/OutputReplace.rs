//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Output::OutputReplace: replace output content
//!
//! ## Contract
//!
//! - `Fn(AppHandle, Vec<Value>) -> Result<Value, String>`: reads `channel` from
//!   slot 0 and `text` from slot 1 with `ArgString`, emits
//!   `sky://output/replace` with the generated `OutputReplaceDTO` `{ channel,
//!   value }` and returns `null`.
//! - `MUST NOT` reject a missing or non-string argument; `ArgString` yields
//!   `""`.
//!
//! ## Limits
//!
//! - Ignores the `emit` result; delivery is not guaranteed. The emit goes
//!   through `IPC::SkyEmit::LogSkyEmit`, which logs the outcome and counts a
//!   failed emit as a bounded gap under `ReactorBestEffort`.
//! - Does not check that the channel exists.

/// Emits `sky://output/replace` with `{ channel, value }` from slots 0 and 1
/// and returns JSON `null`.
///
/// Always returns `Ok`; emit failures are ignored.
pub async fn Fn(
	ApplicationHandle: AppHandle,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let ChannelName = ArgString(&Arguments, 0);

	let Text = ArgString(&Arguments, 1);

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&ApplicationHandle,
		SkyEvent::Enum::OutputReplace.AsStr(),
		OutputReplaceDTO { channel: ChannelName, value: Text },
	);

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Output:OutputReplace",
		),
	)
}

use Common::Generated::Contract::CrossLanguage::OutputReplaceDTO;

use Common::IPC::SkyEvent;

use serde_json::Value;

use tauri::AppHandle;

use crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgString::Fn as ArgString;
