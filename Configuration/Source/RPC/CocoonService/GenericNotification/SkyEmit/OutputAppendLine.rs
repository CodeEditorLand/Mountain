//! # SkyEmit::OutputAppendLine: append one complete line
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: appends `"\n"` to `value`, records it via
//!   `OutputAppend::RecordAppend`, then offers it to the per-channel
//!   coalescer.
//! - `MUST` emit `sky://output/append` to `main` with `{ channel, text }` only
//!   when the coalescer returns `false` (mechanism: early `return`).
//!
//! ## Limits
//!
//! - Does not bypass the coalescer: a queued line is flushed by the Vine-side
//!   buffer with the same `{channel, value}` shape as `OutputAppend`.
//! - An empty `channel` is not recorded; the event is still emitted.
//! - Retained text is capped by `OutputChannelStateDTO::Append`; an append
//!   error is ignored.

use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Append one newline-terminated line to an output channel.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let Channel = M!(Params |> Key("channel") |> Texted |> Or("") |> Genic);

	let Line = M!(Params |> Key("value") |> Texted |> Or("") |> Genic);

	let Text = format!("{}\n", Line);

	super::OutputAppend::RecordAppend(Environment, &Channel, &Text);

	if crate::Vine::Server::Notification::OutputChannelCoalesce::Fn(
		&Environment.ApplicationHandle,
		Channel.clone(),
		Text.clone(),
	) {
		return;
	}

	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://output/append",
		json!({ "channel": Channel, "text": Text }),
	);
}
