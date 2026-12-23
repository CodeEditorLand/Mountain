//! # LibraryMountain::Environment::OutputProvider::ChannelLifecycle: output channel creation and disposal
//!
//! ## Contract
//!
//! - `RegisterChannel(<Env>, <Name>, <LanguageID>) -> Result<String,
//!   Error_Common::Enum>`: validates the name (non-empty, at most 256 bytes)
//!   and language id (at most 64 bytes), inserts an `OutputChannelStateDTO`
//!   under the channel name when absent, emits `OutputCreate`, and returns the
//!   name as the channel identifier.
//! - `DisposeChannel(<Env>, <ChannelID>) -> Result<(), Error_Common::Enum>`:
//!   removes the channel, emits `OutputDispose`, and notifies the extension
//!   host's `ExtHostOutputService$setVisibleChannel` with the remaining visible
//!   channel (or `null` when none is visible).
//! - Refuses an empty or overlong name or an overlong language id with
//!   `InvalidArgument`; emit failures map to `UserInterfaceInteraction`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Length checks use byte lengths (`str::len`), not character counts, though
//!   the messages say "characters".
//! - `RegisterChannel` emits `OutputCreate` even when the channel already
//!   exists, and leaves the existing state untouched.
//! - `DisposeChannel` ignores the removal result and emits `OutputDispose` even
//!   for an unknown channel. The visibility notification is best-effort and
//!   derives the visible channel from `OutputChannels` (first `IsVisible` row
//!   by id), so it can differ from the workbench's active channel while the
//!   Output view is closed.

use Common::{Error::Common as Error_Common, IPC::SkyEvent};
use serde_json::json;
use tauri::Emitter;

use crate::{
	ApplicationState::DTO::OutputChannelStateDTO::OutputChannelStateDTO,
	Environment::Utility,
	dev_log,
};

use super::ChannelVisibility::{NotifyVisibleChannel, VisibleChannelOf};

/// Registers a new output channel.
pub(super) async fn RegisterChannel(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	name:String,

	language_identifier:Option<String>,
) -> Result<String, Error_Common::Enum> {
	dev_log!("output", "[OutputProvider] Registering channel: '{}'", name);

	// Validate channel name
	if name.is_empty() {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"Name".into(),
			Reason:"Channel name cannot be empty".into(),
		});
	}

	if name.len() > 256 {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"Name".into(),
			Reason:"Channel name exceeds maximum length of 256 characters"
				.into(),
		});
	}

	// Validate language identifier length if provided
	match language_identifier {
		Some(ref lang_id) => {
			if lang_id.len() > 64 {
				return Err(Error_Common::Enum::InvalidArgument {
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

	let event_payload = json!({ "id": channel_identifier, "languageId": language_identifier, "name": name });

	env.ApplicationHandle
		.emit(SkyEvent::Enum::OutputCreate.AsStr(), event_payload)
		.map_err(|Error| {
			Error_Common::Enum::UserInterfaceInteraction {
				Reason:Error.to_string(),
			}
		})?;

	Ok(channel_identifier)
}

/// Disposes of an output channel permanently.
pub(super) async fn DisposeChannel(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier:String,
) -> Result<(), Error_Common::Enum> {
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

	let Visible = VisibleChannelOf(
		&env.ApplicationState.Feature.OutputChannels.OutputChannels,
	);

	NotifyVisibleChannel(env, Visible.as_deref()).await;

	env.ApplicationHandle
		.emit(
			SkyEvent::Enum::OutputDispose.AsStr(),
			json!({ "channel": channel_identifier }),
		)
		.map_err(|Error| {
			Error_Common::Enum::UserInterfaceInteraction {
				Reason:Error.to_string(),
			}
		})
}
