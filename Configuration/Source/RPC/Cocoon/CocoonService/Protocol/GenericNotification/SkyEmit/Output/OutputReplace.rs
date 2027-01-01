//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SkyEmit::OutputReplace: replace an output channel
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: reads `channel` (falling back to `name`,
//!   then `handle`, then `""`) and `text` (falling back to `value`, then `""`),
//!   clears the retained buffer, records the replacement, then emits
//!   `sky://output/clear` and `sky://output/append` to `main` with the
//!   generated `OutputClearDTO` `{ channel }` and `OutputAppendDTO` `{ channel,
//!   value }`.
//! - `MUST` clear retained state before emitting the replacement append
//!   (mechanism: sequential `update`/`RecordAppend` then `emit_to`).
//!
//! ## Limits
//!
//! - Emits two renderer events, not one: the clear is observable before the
//!   append.
//! - A missing channel defaults to `""` and the events still fire.
//! - A failed `emit_to` is logged under `sky-emit` and is not reported to the
//!   caller.

/// Replace an output channel's contents with one text block.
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

	let Text = M!(Params |> Key("text") |> Texted |> Or("") |> Genic);

	let Text = match Text.is_empty() {
		true => M!(Params |> Key("value") |> Texted |> Or("") |> Genic),

		false => Text,
	};

	Environment.ApplicationState.Feature.OutputChannels.OutputChannels.update(
		&Channel,

		|_, Entry| {
			Entry.Clear();
		},
	);

	super::OutputAppend::RecordAppend::Fn(Environment, &Channel, &Text);

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://output/clear",

		OutputClearDTO { channel:Channel.clone() },
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://output/clear",

			Error
		);
	}

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://output/append",

		OutputAppendDTO { channel:Channel, value:Text },
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://output/append",

			Error
		);
	}
}

/// `ReactorOutput` mode: awaits the typed `ClearContent` and `RecordAppend`
/// commands before emitting the clear/append pair.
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

	let Text = M!(Params |> Key("text") |> Texted |> Or("") |> Genic);

	let Text = match Text.is_empty() {
		true => M!(Params |> Key("value") |> Texted |> Or("") |> Genic),

		false => Text,
	};

	let _ = Environment
		.ApplicationState
		.Feature
		.OutputChannels
		.OutputChannels
		.ClearContent(&Channel)
		.await;

	super::OutputAppend::RecordAppend::Fn(Environment, &Channel, &Text).await;

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://output/clear",

		OutputClearDTO { channel:Channel.clone() },
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://output/clear",

			Error
		);
	}

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://output/append",

		OutputAppendDTO { channel:Channel, value:Text },
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://output/append",

			Error
		);
	}
}

use serde_json::Value;

use tauri::Emitter;

use Common::Generated::Contract::CrossLanguage::{
	OutputAppendDTO,
	OutputClearDTO,
};

use crate::Environment::MountainEnvironment::MountainEnvironment;
