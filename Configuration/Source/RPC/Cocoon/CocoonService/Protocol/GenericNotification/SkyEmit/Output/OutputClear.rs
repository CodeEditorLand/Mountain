//! # SkyEmit::Output::OutputClear: empty an output channel
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: clears the stored buffer for `channel`
//!   (falling back to `name`, then `handle`) and emits `sky://output/clear` to
//!   `main` with `{ channel }`.
//! - `MUST` clear retained state before emitting (mechanism: sequential
//!   `update` then `emit_to`).
//! - A missing `channel` defaults to `""` and the event still fires (mechanism:
//!   `Or`).
//!
//! ## Limits
//!
//! - Does not create a channel entry when `channel` is absent.
//! - Ignores the result of `emit_to`; a failed emit is logged under `sky-emit`
//!   and is not reported to the caller.

/// Clear a stored output channel and tell the renderer.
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
			Entry.Clear();
		},
	);

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://output/clear",

		OutputClearDTO { channel:Channel },
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://output/clear",

			Error
		);
	}
}

/// `ReactorOutput` mode: awaits the typed `ClearContent` command before
/// emitting `sky://output/clear`.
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
		.ClearContent(&Channel)
		.await;

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://output/clear",

		OutputClearDTO { channel:Channel },
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://output/clear",

			Error
		);
	}
}

use serde_json::Value;

use tauri::Emitter;

use Common::Generated::Contract::CrossLanguage::OutputClearDTO;

use crate::Environment::MountainEnvironment::MountainEnvironment;
