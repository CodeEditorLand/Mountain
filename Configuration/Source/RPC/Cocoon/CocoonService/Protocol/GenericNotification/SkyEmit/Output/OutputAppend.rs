//! # SkyEmit::Output::OutputAppend: add text to an output channel
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: records non-empty `channel`/`value` text in
//!   `Feature.OutputChannels`, then offers it to the per-channel coalescer.
//!   `channel` falls back to `name`, then `handle`; text falls back from
//!   `value` to `text`.
//! - `MUST` emit `sky://output/append` to `main` with `{ channel, value }` only
//!   when the coalescer returns `false` (mechanism: `match`).
//! - `MUST` record before coalescing so retained state exists even when the
//!   renderer is behind.
//!
//! ## Limits
//!
//! - Retained text is capped by `OutputChannelStateDTO::Append` (10,000,000
//!   bytes); an append error is ignored.
//! - Empty `channel` or text is not recorded; the event is still emitted.
//! - A failed `emit_to` is logged under `sky-emit` and is not reported to the
//!   caller.

/// Append text to an output channel, coalescing renderer events per channel.
#[cfg(not(feature = "ReactorOutput"))]
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let Channel = M!(Params |> Key("channel") |> Texted |> Or("") |> Genic);

	// Cocoon's `outputChannel.append` uses `handle`/`name` and `value`.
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

	let Text = M!(Params |> Key("value") |> Texted |> Or("") |> Genic);

	let Text = match Text.is_empty() {
		true => M!(Params |> Key("text") |> Texted |> Or("") |> Genic),

		false => Text,
	};

	RecordAppend::Fn(Environment, &Channel, &Text);

	// Coalesce per channel: `true` means the Vine-side buffer will flush one
	// `sky://output/append` carrying `{channel, value}`; `false` emits the same
	// generated payload inline below.
	#[cfg(feature = "RouteCocoon")]
	{
		// Unified core: every flavor compiles the coalescer; only routes that
		// use the Vine server offer their append to it.
		if crate::Route::Branch::Predicate::Uses_Vine_Server::Fn(
			&crate::Route::Resolution::Active::Fn(),
		) {
			match crate::Vine::Server::Notification::OutputChannelCoalesce::Fn(
				&Environment.ApplicationHandle,

				Channel.clone(),

				Text.clone(),
			) {
				true => return,

				false => {},
			}
		}
	}

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://output/append",

		OutputAppendDTO { channel:Channel, value:Text },
	) {
		Hosted::Diagnostic_Log!(
			Hosted::Diagnostic::Code::MountainSkyEmitDeliveryFailed,

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://output/append",

			Error;
			"channel" => "sky://output/append",

			"error" => Error,

			"target" => "main"
		);
	}
}

/// `ReactorOutput` mode: awaits the typed retention command before offering
/// the text to the coalescer or emitting it.
#[cfg(feature = "ReactorOutput")]
pub async fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let Channel = M!(Params |> Key("channel") |> Texted |> Or("") |> Genic);

	// Cocoon's `outputChannel.append` uses `handle`/`name` and `value`.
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

	let Text = M!(Params |> Key("value") |> Texted |> Or("") |> Genic);

	let Text = match Text.is_empty() {
		true => M!(Params |> Key("text") |> Texted |> Or("") |> Genic),

		false => Text,
	};

	RecordAppend::Fn(Environment, &Channel, &Text).await;

	#[cfg(feature = "RouteCocoon")]
	{
		if crate::Route::Branch::Predicate::Uses_Vine_Server::Fn(
			&crate::Route::Resolution::Active::Fn(),
		) {
			match crate::Vine::Server::Notification::OutputChannelCoalesce::Fn(
				&Environment.ApplicationHandle,

				Channel.clone(),

				Text.clone(),
			) {
				true => return,

				false => {},
			}
		}
	}

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://output/append",

		OutputAppendDTO { channel:Channel, value:Text },
	) {
		Hosted::Diagnostic_Log!(
			Hosted::Diagnostic::Code::MountainSkyEmitDeliveryFailed,

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://output/append",

			Error;
			"channel" => "sky://output/append",

			"error" => Error,

			"target" => "main"
		);
	}
}

pub(super) mod RecordAppend;

use serde_json::Value;

use tauri::Emitter;

use Common::Generated::Contract::CrossLanguage::OutputAppendDTO;

use crate::Environment::MountainEnvironment::MountainEnvironment;
