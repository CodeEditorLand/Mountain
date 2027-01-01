//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Output::OutputShow: show an output channel
//!
//! ## Contract
//!
//! - `Fn(AppHandle, Vec<Value>) -> Result<Value, String>`: reads `channel` from
//!   slot 0 (default `""`), emits `sky://output/show` with `{ channel }` and
//!   returns `null`.
//!
//! ## Limits
//!
//! - Ignores the `emit` result; delivery is not guaranteed. The emit goes
//!   through `IPC::SkyEmit::LogSkyEmit`, which logs the outcome and counts a
//!   failed emit as a bounded gap under `ReactorBestEffort`.
//! - Does not check that the channel exists.

/// Emits `sky://output/show` with `{ channel }` from slot 0 and returns JSON
/// `null`.
///
/// Always returns `Ok`; emit failures are ignored.
pub async fn Fn(
	ApplicationHandle: AppHandle,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let ChannelName = M!(Arguments |> Key(0) |> Texted |> Or("") |> Genic);

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&ApplicationHandle,
		SkyEvent::Enum::OutputShow.AsStr(),
		OutputShowDTO {
			channel: ChannelName,
			preserve_focus: None,
			visible: None,
		},
	);

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Output:OutputShow",
		),
	)
}

use Common::{
	Generated::Contract::CrossLanguage::OutputShowDTO,
	IPC::SkyEvent,
};
use serde_json::Value;
use tauri::AppHandle;
