//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Output::OutputCreate: create an output channel
//!
//! ## Contract
//!
//! - `Fn(AppHandle, Vec<Value>) -> Result<Value, String>`: reads the channel
//!   name from slot 0 (default `"Output"`), emits `sky://output/create` with `{
//!   id, name }` when the `main` window exists, and returns `{ channelName }`.
//! - Refuses `Fn` ... `ApplicationHandle` ... when no `main` window exists: no
//!   event is emitted and `{ channelName }` is still returned (mechanism:
//!   `match` on `get_webview_window("main")`).
//!
//! ## Limits
//!
//! - Ignores the window-gated emit result; delivery is not guaranteed. While
//!   the `main` window is present the emit goes through
//!   `IPC::SkyEmit::LogSkyEmit`, which logs the outcome and counts a failed
//!   emit as a bounded gap under `ReactorBestEffort`.
//! - Does not validate or deduplicate the channel name.

/// Creates an output channel from slot 0 (default `"Output"`), emits
/// `sky://output/create` when the `main` window exists, and returns
/// `{ channelName }`.
///
/// Always returns `Ok`; emit failures are ignored.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let ChannelName =
		M!(Arguments |> Key(0) |> Texted |> Or("Output") |> Genic);

	dev_log!("output", "output:create channel='{}'", ChannelName);

	// Notify Sky to register the channel in the Output panel.
	match ApplicationHandle.get_webview_window("main") {
		Some(_) => {
			let _ = crate::IPC::SkyEmit::LogSkyEmit(
				&ApplicationHandle,

				"sky://output/create",

				OutputCreateDTO {
					id:ChannelName.clone(),
					name:ChannelName.clone(),
				},
			);
		},

		None => {},
	}

	Ok(json!({ "channelName": ChannelName }))
}

use serde_json::{Value, json};

use tauri::{AppHandle, Manager};

use Common::Generated::Contract::CrossLanguage::OutputCreateDTO;

use crate::dev_log;
