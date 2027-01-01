//! # SkyEmit::Output::OutputDispose: retire an output channel
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: removes `channel` (falling back to `name`,
//!   then `handle`) from `Feature.OutputChannels`, then emits
//!   `sky://output/dispose` to `main` with `{ channel }`.
//! - `MUST` remove retained state before emitting (mechanism: sequential
//!   `Remove` then `emit_to`).
//! - A missing `channel` defaults to `""` and the event still fires (mechanism:
//!   `Or`).
//!
//! ## Limits
//!
//! - Does not remove anything when the channel is absent.
//! - Ignores the result of `emit_to`; a failed emit is logged under `sky-emit`
//!   and is not reported to the caller.

/// Remove an output channel and tell the renderer it was disposed.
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

	Environment.ApplicationState.Feature.OutputChannels.Remove(&Channel);

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://output/dispose",

		OutputDisposeDTO { channel:Channel },
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://output/dispose",

			Error
		);
	}
}

/// `ReactorOutput` mode: awaits the typed `Remove` command before emitting
/// `sky://output/dispose`.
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

	Environment.ApplicationState.Feature.OutputChannels.Remove(&Channel).await;

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://output/dispose",

		OutputDisposeDTO { channel:Channel },
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://output/dispose",

			Error
		);
	}
}

use serde_json::Value;

use tauri::Emitter;

use Common::Generated::Contract::CrossLanguage::OutputDisposeDTO;

use crate::Environment::MountainEnvironment::MountainEnvironment;
