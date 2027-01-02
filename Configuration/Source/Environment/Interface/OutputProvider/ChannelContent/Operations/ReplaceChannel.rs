//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelContent::Operations::ReplaceChannel: replaces the buffer of the named channel, then emits `OutputReplace`

/// Replaces the buffer of the named channel, then emits `OutputReplace`.
#[cfg(not(feature = "ReactorOutput"))]
pub(crate) fn Fn<F>(
	Channels: &ChannelsState,

	ChannelIdentifier: &str,

	Value: &str,

	Emit: F,
) -> Result<(), Error_Common::ErrorCommon>
where
	F: Fn(&str, Value) -> Result<(), String>, {
	match {
		let Eliminated: Option<Value> =
			Channels.update(ChannelIdentifier, |_, ChannelState| {
				ChannelState.Buffer = Value.to_string();

				json!({ "channel": ChannelIdentifier, "content": Value })
			});

		Eliminated
	} {
		Some(Payload) => {
			return Emit(SkyEvent::Enum::OutputReplace.AsStr(), Payload)
				.map_err(|Error| {
					Error_Common::ErrorCommon::UserInterfaceInteraction {
						Reason: Error,
					}
				});
		},

		None => {},
	}

	dev_log!(
		"output",
		"warn: [OutputProvider] Channel '{}' not found for replace.",
		ChannelIdentifier
	);

	Ok(())
}

/// `ReactorOutput` mode: sends a typed `ReplaceContent` command to the output
/// channels reactor, then emits `OutputReplace` after the actor replies.
#[cfg(feature = "ReactorOutput")]
pub(crate) async fn Fn<F>(
	Channels: &ChannelsState,

	ChannelIdentifier: &str,

	Value: &str,

	Emit: F,
) -> Result<(), Error_Common::ErrorCommon>
where
	F: Fn(&str, Value) -> Result<(), String>, {
	match {
		let Eliminated: Option<Value> =
			Channels.ReplaceContent(ChannelIdentifier, Value).await.map(
				|()| json!({ "channel": ChannelIdentifier, "content": Value }),
			);

		Eliminated
	} {
		Some(Payload) => {
			return Emit(SkyEvent::Enum::OutputReplace.AsStr(), Payload)
				.map_err(|Error| {
					Error_Common::ErrorCommon::UserInterfaceInteraction {
						Reason: Error,
					}
				});
		},

		None => {},
	}

	dev_log!(
		"output",
		"warn: [OutputProvider] Channel '{}' not found for replace.",
		ChannelIdentifier
	);

	Ok(())
}

use std::sync::Arc;

use Common::{Error::Common as Error_Common, IPC::SkyEvent};
use serde_json::{Value, json};
use tauri::Emitter;

use crate::{
	ApplicationState::DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO as OutputChannelStateDTO,
	Environment::Utility,
	dev_log,
};
use super::super::Types::ChannelsState::TypesChannelsStateTypeType as ChannelsState;
