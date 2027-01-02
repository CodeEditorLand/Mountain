//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelLifecycle::RegisterChannel: registers a new output channel

/// Registers a new output channel.
pub(crate) async fn Fn(
	env: &crate::Environment::MountainEnvironment::MountainEnvironment,

	name: String,

	language_identifier: Option<String>,
) -> Result<String, Error_Common::ErrorCommon> {
	dev_log!("output", "[OutputProvider] Registering channel: '{}'", name);

	// Validate channel name
	if name.is_empty() {
		return Err(Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "Name".into(),
			Reason: "Channel name cannot be empty".into(),
		});
	}

	if name.len() > 256 {
		return Err(Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "Name".into(),
			Reason: "Channel name exceeds maximum length of 256 characters"
				.into(),
		});
	}

	// Validate language identifier length if provided
	match language_identifier {
		Some(ref lang_id) => {
			if lang_id.len() > 64 {
				return Err(Error_Common::ErrorCommon::InvalidArgument {
					ArgumentName: "LanguageIdentifier".into(),
					Reason: "Language identifier exceeds maximum length of 64 \
					        characters"
						.into(),
				});
			}
		},

		None => {},
	}

	let channel_identifier = name.clone();

	#[cfg(not(feature = "ReactorOutput"))]
	{
		let Channels =
			&env.ApplicationState.Feature.OutputChannels.OutputChannels;

		if !Channels.contains_key(&channel_identifier) {
			// swallow-policy: justified: map insert returns the replaced
			// channel entry; not a failure
			let _ = Channels.insert(
				channel_identifier.clone(),
				OutputChannelStateDTO::Create(
					&name,
					language_identifier.clone(),
				)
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
	}

	#[cfg(feature = "ReactorOutput")]
	{
		let Created =
			OutputChannelStateDTO::Create(&name, language_identifier.clone())
				.unwrap_or_else(|e| {
					dev_log!(
						"output",
						"error: [OutputProvider] Failed to create output \
						 channel: {}",
						e
					);

					OutputChannelStateDTO::default()
				});

		// swallow-policy: justified: AddIfAbsent answers whether the channel
		// already existed; not a failure
		let _ = env
			.ApplicationState
			.Feature
			.OutputChannels
			.OutputChannels
			.AddIfAbsent(channel_identifier.clone(), Created)
			.await;
	}

	let event_payload = json!({ "id": channel_identifier, "languageId": language_identifier, "name": name });

	env.ApplicationHandle
		.emit(SkyEvent::Enum::OutputCreate.AsStr(), event_payload)
		.map_err(|Error| {
			Error_Common::ErrorCommon::UserInterfaceInteraction {
				Reason: Error.to_string(),
			}
		})?;

	Ok(channel_identifier)
}

use Common::{Error::Common as Error_Common, IPC::SkyEvent};
use serde_json::json;
use tauri::Emitter;

use crate::{
	ApplicationState::DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO as OutputChannelStateDTO,
	Environment::Utility,
	dev_log,
};
use super::super::ChannelVisibility::{
	Content::NotifyVisibleChannel::Fn as NotifyVisibleChannel,
	Operations::VisibleChannelOf::Fn as VisibleChannelOf,
};
