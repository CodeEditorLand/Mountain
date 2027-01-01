//! # SkyEmit::Output::OutputHide: hide an output channel
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: marks the stored `channel` (falling back to
//!   `name`, then `handle`) hidden and emits `sky://output/hide` to `main` with
//!   `{ channel }`.
//! - `MUST` set visibility before emitting (mechanism: sequential `update` then
//!   `emit_to`).
//! - A missing `channel` defaults to `""` and the event still fires (mechanism:
//!   `Or`).
//!
//! ## Limits
//!
//! - Does not create a channel entry when `channel` is absent.
//! - Does not remove buffered content; use `OutputDispose` to remove the
//!   channel.
//! - Ignores the result of `emit_to`; a failed emit is logged under `sky-emit`
//!   and is not reported to the caller.

/// Mark an output channel hidden and ask the renderer to dismiss it.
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
			Entry.SetVisibility(false);
		},
	);

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://output/hide",

		OutputHideDTO { channel:Channel },
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://output/hide",

			Error
		);
	}
}

/// `ReactorOutput` mode: awaits the typed `SetVisibility { visible: false }`
/// command before emitting `sky://output/hide`.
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
		.SetVisibility(&Channel, false)
		.await;

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://output/hide",

		OutputHideDTO { channel:Channel },
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://output/hide",

			Error
		);
	}
}

use serde_json::Value;

use tauri::Emitter;

use Common::Generated::Contract::CrossLanguage::OutputHideDTO;

use crate::Environment::MountainEnvironment::MountainEnvironment;
