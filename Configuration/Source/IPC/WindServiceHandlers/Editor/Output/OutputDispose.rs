//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Output::OutputDispose: dispose an output channel
//!
//! ## Contract
//!
//! - `Fn(AppHandle, Vec<Value>) -> Result<Value, String>`: reads `channel` from
//!   slot 0 (default `""`), emits `sky://output/dispose` with `{ channel }` and
//!   returns `null`.
//!
//! ## Limits
//!
//! - Ignores the `emit` result; delivery is not guaranteed.
//! - Does not check that the channel exists.

/// Emits `sky://output/dispose` with `{ channel }` from slot 0 and returns
/// JSON `null`.
///
/// Always returns `Ok`; emit failures are ignored.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let ChannelName = M!(Arguments |> Key(0) |> Texted |> Or("") |> Genic);

	let _ = ApplicationHandle.emit(
		SkyEvent::Enum::OutputDispose.AsStr(),

		json!({ "channel": ChannelName }),
	);

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::Struct::New("Output:OutputDispose"),
	)
}

use Common::IPC::SkyEvent;

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter};
