//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Output::OutputAppend: append output text
//!
//! ## Contract
//!
//! - `Fn(AppHandle, Vec<Value>) -> Result<Value, String>`: reads `channel` from
//!   slot 0 and `text` from slot 1 with `ArgString`, emits
//!   `sky://output/append` with `{ channel, text }` and returns `null`.
//! - `MUST NOT` reject a missing or non-string argument; `ArgString` yields
//!   `""`.
//!
//! ## Limits
//!
//! - Ignores the `emit` result; delivery is not guaranteed and failures are not
//!   reported.
//! - Does not check that the channel exists.

/// Emits `sky://output/append` with `{ channel, text }` from slots 0 and 1 and
/// returns JSON `null`.
///
/// Always returns `Ok`; emit failures are ignored.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let ChannelName = ArgString(&Arguments, 0);

	let Text = ArgString(&Arguments, 1);

	let _ = ApplicationHandle.emit(
		SkyEvent::Enum::OutputAppend.AsStr(),

		json!({ "channel": ChannelName, "text": Text }),
	);

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::Struct::New("Output:OutputAppend"),
	)
}

use Common::IPC::SkyEvent;

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter};

use crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgString::Fn as ArgString;
