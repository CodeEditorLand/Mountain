//! # SkyEmit::OutputAppend: add text to an output channel
//!
//! ## What this is
//!
//! Records the text against its channel, then emits it through the per-channel
//! coalescer so a burst of appends becomes one renderer event.
//!
//! ## What it refuses
//!
//! - An unrecorded append: `RecordAppend` runs before the coalescing, so the
//!   channel keeps its full text even when the renderer is behind.

use serde_json::{Value, json};
use tauri::Emitter;

use crate::{
	ApplicationState::DTO::OutputChannelStateDTO::OutputChannelStateDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};

pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let Channel = Params
		.get("channel")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let Text =
		Params.get("value").and_then(|V| V.as_str()).unwrap_or("").to_string();

	RecordAppend(Environment, &Channel, &Text);

	// Coalesce per-channel: the Vine-side buffer flushes one
	// `sky://output/append` carrying the joined text (`{channel, value}`,
	// which Sky's handler reads alongside `text`) instead of one
	// WKWebView IPC event per appended line.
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
