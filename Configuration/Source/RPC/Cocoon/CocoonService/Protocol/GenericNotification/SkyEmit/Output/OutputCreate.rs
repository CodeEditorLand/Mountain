//! # SkyEmit::Output::OutputCreate: register an output channel
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: inserts an `OutputChannelStateDTO` for a
//!   non-empty `id` (falling back to `channel`, then `handle`, then `name`),
//!   sets its `Name` only when the stored name is empty, then emits
//!   `sky://output/create` to `main` with `{ id, name }`. `name` falls back to
//!   `label`.
//! - `MUST NOT` overwrite an existing non-empty channel name (mechanism: `if
//!   Entry.Name.is_empty()`).
//! - A missing `id` or `name` defaults to `""` (mechanism: `Or`); a missing
//!   `id` still reads the Cocoon `outputChannel.create` `handle`/`name` keys.
//!
//! ## Limits
//!
//! - An empty `id` skips registration but the event is still emitted.
//! - Does not validate name length; `OutputChannelStateDTO::Create` is not used
//!   here.
//! - Ignores the result of `emit_to`; a failed emit is logged under `sky-emit`
//!   and is not reported to the caller.

/// Register an output channel and tell the renderer it exists.
#[cfg(not(feature = "ReactorOutput"))]
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let ID = M!(Params |> Key("id") |> Texted |> Or("") |> Genic);

	// Cocoon's `outputChannel.create` uses `handle`/`name` instead of `id`.
	let ID = match ID.is_empty() {
		true => {
			let Channel =
				M!(Params |> Key("channel") |> Texted |> Or("") |> Genic);

			match Channel.is_empty() {
				true => {
					let Handle = M!(Params
						|> Key("handle")
						|> Texted
						|> Or("")
						|> Genic);

					match Handle.is_empty() {
						true => {
							M!(Params
								|> Key("name")
								|> Texted
								|> Or("")
								|> Genic)
						},

						false => Handle,
					}
				},

				false => Channel,
			}
		},

		false => ID,
	};

	let Name = M!(Params |> Key("name") |> Texted |> Or("") |> Genic);

	let Name = match Name.is_empty() {
		true => M!(Params |> Key("label") |> Texted |> Or("") |> Genic),

		false => Name,
	};

	if !ID.is_empty() {
		let _ = Environment
			.ApplicationState
			.Feature
			.OutputChannels
			.OutputChannels
			.update_or_insert(
				ID.clone(),

				OutputChannelStateDTO::default(),

				|_, Entry, _| {
					if Entry.Name.is_empty() {
						Entry.Name = Name.clone();
					}
				},
			);
	}

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://output/create",

		OutputCreateDTO { id:ID, name:Name },
	) {
		Hosted::Diagnostic_Log!(
			Hosted::Diagnostic::Code::MountainSkyEmitDeliveryFailed,

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://output/create",

			Error;
			"channel" => "sky://output/create",

			"error" => Error,

			"target" => "main"
		);
	}
}

/// `ReactorOutput` mode: awaits the typed `Register` command before emitting
/// `sky://output/create`.
#[cfg(feature = "ReactorOutput")]
pub async fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let ID = M!(Params |> Key("id") |> Texted |> Or("") |> Genic);

	// Cocoon's `outputChannel.create` uses `handle`/`name` instead of `id`.
	let ID = match ID.is_empty() {
		true => {
			let Channel =
				M!(Params |> Key("channel") |> Texted |> Or("") |> Genic);

			match Channel.is_empty() {
				true => {
					let Handle = M!(Params
						|> Key("handle")
						|> Texted
						|> Or("")
						|> Genic);

					match Handle.is_empty() {
						true => {
							M!(Params
								|> Key("name")
								|> Texted
								|> Or("")
								|> Genic)
						},

						false => Handle,
					}
				},

				false => Channel,
			}
		},

		false => ID,
	};

	let Name = M!(Params |> Key("name") |> Texted |> Or("") |> Genic);

	let Name = match Name.is_empty() {
		true => M!(Params |> Key("label") |> Texted |> Or("") |> Genic),

		false => Name,
	};

	if !ID.is_empty() {
		Environment
			.ApplicationState
			.Feature
			.OutputChannels
			.OutputChannels
			.Register(ID.clone(), Name.clone())
			.await;
	}

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://output/create",

		OutputCreateDTO { id:ID, name:Name },
	) {
		Hosted::Diagnostic_Log!(
			Hosted::Diagnostic::Code::MountainSkyEmitDeliveryFailed,

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://output/create",

			Error;
			"channel" => "sky://output/create",

			"error" => Error,

			"target" => "main"
		);
	}
}

use serde_json::Value;

use tauri::Emitter;

use Common::Generated::Contract::CrossLanguage::OutputCreateDTO;

use crate::{
	ApplicationState::DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO as OutputChannelStateDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
