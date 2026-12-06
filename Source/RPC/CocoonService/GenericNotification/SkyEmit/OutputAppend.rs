use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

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
	match crate::Vine::Server::Notification::OutputChannelCoalesce::TryEnqueue(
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

	let mut Channels = Environment
		.ApplicationState
		.Feature
		.OutputChannels
		.OutputChannels
		.lock();

	let Entry = Channels.entry(Channel.to_string()).or_default();

	let _ = Entry.Append(Text);
}
