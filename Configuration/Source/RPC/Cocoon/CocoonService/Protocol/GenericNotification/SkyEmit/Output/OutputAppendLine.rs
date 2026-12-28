//! # SkyEmit::Output::OutputAppendLine: append one complete line
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: appends `"\n"` to `value` (falling back to
//!   `text`), records it via `OutputAppend::RecordAppend`, then offers it to
//!   the per-channel coalescer. `channel` falls back to `name`, then `handle`.
//! - `MUST` emit `sky://output/append` to `main` with `{ channel, value }` only
//!   when the coalescer returns `false` (mechanism: early `return`).
//!
//! ## Limits
//!
//! - Does not bypass the coalescer: a queued line is flushed by the Vine-side
//!   buffer with the same `{channel, value}` shape as `OutputAppend`.
//! - An empty `channel` is not recorded; the event is still emitted.
//! - Retained text is capped by `OutputChannelStateDTO::Append`; an append
//!   error is ignored.
//! - A failed `emit_to` is logged under `sky-emit` and is not reported to the
//!   caller.

/// Append one newline-terminated line to an output channel.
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

	let Line = M!(Params |> Key("value") |> Texted |> Or("") |> Genic);

	let Text = format!(
		"{}\n",

		(match Line.is_empty() {
			true => M!(Params |> Key("text") |> Texted |> Or("") |> Genic),

			false => Line,
		})
	);

	super::OutputAppend::RecordAppend::Fn(Environment, &Channel, &Text);

	#[cfg(feature = "RouteCocoon")]
	{
		// Unified core: every flavor compiles the coalescer; only routes that
		// use the Vine server offer their line to it.
		if crate::Route::Branch::Predicate::Uses_Vine_Server::Fn(
			&crate::Route::Resolution::Active::Fn(),
		) {
			if crate::Vine::Server::Notification::OutputChannelCoalesce::Fn(
				&Environment.ApplicationHandle,

				Channel.clone(),

				Text.clone(),
			) {
				return;
			}
		}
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

/// `ReactorOutput` mode: awaits the typed retention command before offering
/// the line to the coalescer or emitting it.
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

	let Line = M!(Params |> Key("value") |> Texted |> Or("") |> Genic);

	let Text = format!(
		"{}\n",

		(match Line.is_empty() {
			true => M!(Params |> Key("text") |> Texted |> Or("") |> Genic),

			false => Line,
		})
	);

	super::OutputAppend::RecordAppend::Fn(Environment, &Channel, &Text).await;

	#[cfg(feature = "RouteCocoon")]
	{
		if crate::Route::Branch::Predicate::Uses_Vine_Server::Fn(
			&crate::Route::Resolution::Active::Fn(),
		) {
			if crate::Vine::Server::Notification::OutputChannelCoalesce::Fn(
				&Environment.ApplicationHandle,

				Channel.clone(),

				Text.clone(),
			) {
				return;
			}
		}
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

use Common::Generated::Contract::CrossLanguage::OutputAppendDTO;

use crate::Environment::MountainEnvironment::MountainEnvironment;
