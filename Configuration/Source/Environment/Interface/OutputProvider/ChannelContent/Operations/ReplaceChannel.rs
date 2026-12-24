//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelContent::Operations::ReplaceChannel: leaf

use std::sync::Arc;
use bbtree::BBTreeMap;
use Common::{Error::Common as Error_Common, IPC::SkyEvent};
use serde_json::{Value, json};
use tauri::Emitter;
use crate::{
	ApplicationState::DTO::Surface::OutputChannelStateDTO::Struct as OutputChannelStateDTO,
	Environment::Utility,
	dev_log,
};

use super::super::Types::ChannelsState::Type as ChannelsState;
/// Replaces the buffer of the named channel, then emits `OutputReplace`.
pub(in crate::Environment::Interface::OutputProvider::ChannelContent) fn Fn<F>(
	Channels:&ChannelsState,

	ChannelIdentifier:&str,

	Value:&str,

	Emit:F,
) -> Result<(), Error_Common::Enum>
where
	F: Fn(&str, Value) -> Result<(), String>, {
	let Payload:Option<Value> =
		Channels.update(ChannelIdentifier, |_, ChannelState| {
			ChannelState.Buffer = Value.to_string();

			json!({ "channel": ChannelIdentifier, "content": Value })
		});

	match Payload {
		Some(Payload) => {
			return Emit(SkyEvent::Enum::OutputReplace.AsStr(), Payload)
				.map_err(|Error| {
					Error_Common::Enum::UserInterfaceInteraction {
						Reason:Error,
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
