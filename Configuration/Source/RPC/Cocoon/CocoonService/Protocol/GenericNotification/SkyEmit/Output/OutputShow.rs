//! # SkyEmit::Output::OutputShow: reveal an output channel
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: marks the stored `channel` (falling back to
//!   `name`, then `handle`) visible and emits `sky://output/show` to `main`
//!   with `{ channel }`.
//! - `MUST` set visibility before emitting (mechanism: sequential `update` then
//!   `emit_to`).
//! - A missing `channel` defaults to `""` and the event still fires (mechanism:
//!   `Or`).
//!
//! ## Limits
//!
//! - Does not create a channel entry when `channel` is absent.
//! - Ignores the result of `emit_to`; a failed emit is logged under `sky-emit`
//!   and is not reported to the caller.

/// Mark an output channel visible and ask the renderer to show it.
#[cfg(not(feature = "ReactorOutput"))]
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let Channel = M!(Params |> Key("channel") |> Texted |> Or("") |> Genic);

	let Channel = match Channel.is_empty() {
		true => {
			let Named = M!(Params |> Key("name") |> Texted |> Or("") |> Genic);

			match Named.is_empty() {
				true => {
					M!(Params |> Key("handle") |> Texted |> Or("") |> Genic)
				},

				false => Named,
			}
		},

		false => Channel,
	};

	Environment.ApplicationState.Feature.OutputChannels.OutputChannels.update(
		&Channel,

		|_, Entry| {
			Entry.SetVisibility(true);
		},
	);

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://output/show",

		OutputShowDTO { channel:Channel, preserve_focus:None, visible:None },
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://output/show",

			Error
		);
	}
}

/// `ReactorOutput` mode: awaits the typed `SetVisibility { visible: true }`
/// command before emitting `sky://output/show`.
#[cfg(feature = "ReactorOutput")]
pub async fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let Channel = M!(Params |> Key("channel") |> Texted |> Or("") |> Genic);

	let Channel = match Channel.is_empty() {
		true => {
			let Named = M!(Params |> Key("name") |> Texted |> Or("") |> Genic);

			match Named.is_empty() {
				true => {
					M!(Params |> Key("handle") |> Texted |> Or("") |> Genic)
				},

				false => Named,
			}
		},

		false => Channel,
	};

	let _ = Environment
		.ApplicationState
		.Feature
		.OutputChannels
		.OutputChannels
		.SetVisibility(&Channel, true)
		.await;

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://output/show",

		OutputShowDTO { channel:Channel, preserve_focus:None, visible:None },
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://output/show",

			Error
		);
	}
}

use serde_json::Value;

use tauri::Emitter;

use Common::Generated::Contract::CrossLanguage::OutputShowDTO;

use crate::Environment::MountainEnvironment::MountainEnvironment;
