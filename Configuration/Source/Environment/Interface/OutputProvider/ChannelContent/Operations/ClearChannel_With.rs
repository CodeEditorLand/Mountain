//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelContent::Operations::ClearChannel_With: clears the buffer of the named channel, then emits `OutputClear`

/// Clears the buffer of the named channel, then emits `OutputClear`.
#[cfg(not(feature = "ReactorOutput"))]
pub(crate) fn Fn<F>(
	Channels: &ChannelsState,

	ChannelIdentifier: &str,

	Emit: F,
) -> Result<(), Error_Common::ErrorCommon>
where
	F: Fn(&str, Value) -> Result<(), String>, {
	match {
		let Eliminated: Option<Value> =
			Channels.update(ChannelIdentifier, |_, ChannelState| {
				ChannelState.Buffer.clear();

				json!({ "channel": ChannelIdentifier })
			});

		Eliminated
	} {
		Some(Payload) => {
			return Emit(SkyEvent::Enum::OutputClear.AsStr(), Payload).map_err(
				|Error| {
					Error_Common::ErrorCommon::UserInterfaceInteraction {
						Reason: Error,
					}
				},
			);
		},

		None => {},
	}

	dev_log!(
		"output",
		"warn: [OutputProvider] Channel '{}' not found for clear.",
		ChannelIdentifier
	);

	Ok(())
}

/// `ReactorOutput` mode: sends a typed `ClearContent` command to the output
/// channels reactor, then emits `OutputClear` after the actor replies.
#[cfg(feature = "ReactorOutput")]
pub(crate) async fn Fn<F>(
	Channels: &ChannelsState,

	ChannelIdentifier: &str,

	Emit: F,
) -> Result<(), Error_Common::ErrorCommon>
where
	F: Fn(&str, Value) -> Result<(), String>, {
	match {
		let Eliminated: Option<Value> = Channels
			.ClearContent(ChannelIdentifier)
			.await
			.map(|()| json!({ "channel": ChannelIdentifier }));

		Eliminated
	} {
		Some(Payload) => {
			return Emit(SkyEvent::Enum::OutputClear.AsStr(), Payload).map_err(
				|Error| {
					Error_Common::ErrorCommon::UserInterfaceInteraction {
						Reason: Error,
					}
				},
			);
		},

		None => {},
	}

	dev_log!(
		"output",
		"warn: [OutputProvider] Channel '{}' not found for clear.",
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
