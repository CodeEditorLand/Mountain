//! # SkyEmit::OutputAppend: add text to an output channel
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: records non-empty `channel`/`value` text in
//!   `Feature.OutputChannels`, then offers it to the per-channel coalescer.
//! - `MUST` emit `sky://output/append` to `main` with `{ channel, text }` only
//!   when the coalescer returns `false` (mechanism: `match`).
//! - `MUST` record before coalescing so retained state exists even when the
//!   renderer is behind.
//!
//! ## Limits
//!
//! - Retained text is capped by `OutputChannelStateDTO::Append` (10,000,000
//!   bytes); an append error is ignored.
//! - Empty `channel` or `value` is not recorded; the event is still emitted.

use serde_json::{Value, json};

use tauri::Emitter;

use crate::{
	ApplicationState::DTO::OutputChannelStateDTO::OutputChannelStateDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};

/// Append text to an output channel, coalescing renderer events per channel.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let Channel = M!(Params |> Key("channel") |> Texted |> Or("") |> Genic);

	let Text = M!(Params |> Key("value") |> Texted |> Or("") |> Genic);

	RecordAppend(Environment, &Channel, &Text);

	// Coalesce per channel: `true` means the Vine-side buffer will flush one
	// `sky://output/append` carrying `{channel, value}`; `false` emits
	// `{channel, text}` inline below.
	match crate::Vine::Server::Notification::OutputChannelCoalesce::Fn(
		&Environment.ApplicationHandle,

		Channel.clone(),

		Text.clone(),
	) {
		true => return,

		false => {},
	}

	let _ = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://output/append",

		json!({ "channel": Channel, "text": Text }),
	);
}

/// Retains appended text in `Feature.OutputChannels` so
/// `sky:replay-events` can rebuild the Output panel after a late
/// SkyBridge boot. The DTO's `Append` enforces the per-channel byte cap.
pub(super) fn RecordAppend(
	Environment:&MountainEnvironment,

	Channel:&str,

	Text:&str,
) {

	match Channel.is_empty() || Text.is_empty() {
		true => return,

		false => {},
	}

	let _ = Environment
		.ApplicationState
		.Feature
		.OutputChannels
		.OutputChannels
		.update_or_insert(
			Channel.to_string(),

			OutputChannelStateDTO::default(),

			|_, Entry, _| {
				let _ = Entry.Append(Text);
			},
		);
}
