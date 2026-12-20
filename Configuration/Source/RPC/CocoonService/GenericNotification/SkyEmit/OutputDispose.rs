//! # SkyEmit::OutputDispose: retire an output channel
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: removes `channel` from
//!   `Feature.OutputChannels`, then emits `sky://output/dispose` to `main` with
//!   `{ channel }`.
//! - `MUST` remove retained state before emitting (mechanism: sequential
//!   `Remove` then `emit_to`).
//! - A missing `channel` defaults to `""` and the event still fires (mechanism:
//!   `Or`).
//!
//! ## Limits
//!
//! - Does not remove anything when the channel is absent.
//! - Ignores the result of `emit_to`.

use serde_json::{Value, json};

use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Remove an output channel and tell the renderer it was disposed.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let Channel = M!(Params |> Key("channel") |> Texted |> Or("") |> Genic);

	Environment.ApplicationState.Feature.OutputChannels.Remove(&Channel);

	let _ = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://output/dispose",

		json!({ "channel": Channel }),
	);
}
