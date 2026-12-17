//! # Mountain::Environment::OutputProvider::ChannelLifecycle
//!
//! ## What this is
//!
//! Output channel creation and disposal: `register_channel` validates the name
//! (≤256 chars) and language id (≤64), inserts into `OutputChannels` and emits
//! `OutputCreate`; `dispose_channel` removes it and emits `OutputDispose`.
//!
//! ## What it refuses
//!
//! - Empty/overlong names or overlong language ids: `InvalidArgument`; emit
//!   failures: `UserInterfaceInteraction`.

use CommonLibrary::{Error::Common, IPC::SkyEvent};
use serde_json::json;
use tauri::Emitter;

use crate::{
	ApplicationState::DTO::OutputChannelStateDTO::OutputChannelStateDTO,
	Environment::Utility,
	dev_log,
};

/// Registers a new output channel.
pub(super) async fn register_channel(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	name:String,

	language_identifier:Option<String>,
) -> Result<String, Common::Enum> {
	dev_log!("output", "[OutputProvider] Registering channel: '{}'", name);

	// Validate channel name
	if name.is_empty() {
		return Err(Common::Enum::InvalidArgument {
			ArgumentName:"Name".into(),
			Reason:"Channel name cannot be empty".into(),
		});
	}

	if name.len() > 256 {
		return Err(Common::Enum::InvalidArgument {
			ArgumentName:"Name".into(),
			Reason:"Channel name exceeds maximum length of 256 characters"
				.into(),
		});
	}

	// Validate language identifier length if provided
	match language_identifier {
		Some(ref lang_id) => {
			if lang_id.len() > 64 {
				return Err(Common::Enum::InvalidArgument {
					ArgumentName:"LanguageIdentifier".into(),
					Reason:"Language identifier exceeds maximum length of 64 \
					        characters"
						.into(),
				});
			}
		},

		None => {},
	}

	let channel_identifier = name.clone();

	let Channels = &env.ApplicationState.Feature.OutputChannels.OutputChannels;

	if !Channels.contains_key(&channel_identifier) {
		let _ = Channels.insert(
			channel_identifier.clone(),
			OutputChannelStateDTO::Create(&name, language_identifier.clone())
				.unwrap_or_else(|e| {
					dev_log!(
						"output",
						"error: [OutputProvider] Failed to create output \
						 channel: {}",
						e
					);

					OutputChannelStateDTO::default()
				}),
		);
	}

	let event_payload = json!({ "id": channel_identifier, "name": name, "languageId": language_identifier });

	env.ApplicationHandle
		.emit(SkyEvent::Enum::OutputCreate.AsStr(), event_payload)
		.map_err(|Error| {
			Common::Enum::UserInterfaceInteraction { Reason:Error.to_string() }
		})?;

	Ok(channel_identifier)
}

/// Disposes of an output channel permanently.
pub(super) async fn dispose_channel(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier:String,
) -> Result<(), Common::Enum> {
	dev_log!(
		"output",
		"[OutputProvider] Disposing channel: '{}'",
		channel_identifier
	);

	env.ApplicationState
		.Feature
		.OutputChannels
		.OutputChannels
		.remove(&channel_identifier);

	env.ApplicationHandle
		.emit(
			SkyEvent::Enum::OutputDispose.AsStr(),
			json!({ "channel": channel_identifier }),
		)
		.map_err(|Error| {
			Common::Enum::UserInterfaceInteraction { Reason:Error.to_string() }
		})
}
