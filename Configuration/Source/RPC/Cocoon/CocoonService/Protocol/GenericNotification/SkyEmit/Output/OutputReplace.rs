//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SkyEmit::OutputReplace: replace an output channel
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: reads `channel` (falling back to `name`,
//!   then `handle`, then `""`) and `text` (falling back to `value`, then `""`),
//!   clears the retained buffer, records the replacement, then emits
//!   `sky://output/clear` and `sky://output/append` to `main` with `{ channel
//!   }` and `{ channel, text }`.
//! - `MUST` clear retained state before emitting the replacement append
//!   (mechanism: sequential `update`/`RecordAppend` then `emit_to`).
//!
//! ## Limits
//!
//! - Emits two renderer events, not one: the clear is observable before the
//!   append.
//! - A missing channel defaults to `""` and the events still fire.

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

	let _ = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://output/clear",

		json!({ "channel": Channel }),
	);

	let _ = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://output/append",

		json!({ "channel": Channel, "text": Text }),
	);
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

	let _ = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://output/clear",

		json!({ "channel": Channel }),
	);

	let _ = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://output/append",

		json!({ "channel": Channel, "text": Text }),
	);
}

use serde_json::{Value, json};

use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;
