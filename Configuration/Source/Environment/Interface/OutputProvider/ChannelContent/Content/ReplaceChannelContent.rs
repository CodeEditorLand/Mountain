//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelContent::Content::ReplaceChannelContent: leaf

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

use super::super::Operations::ReplaceChannel::Fn as ReplaceChannel;
/// Replaces the entire content of an output channel.
pub(in crate::Environment::Interface::OutputProvider) async fn Fn(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier:String,

	value:String,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"output",
		"[OutputProvider] Replacing content of channel: '{}'",
		channel_identifier
	);

	ReplaceChannel(
		&env.ApplicationState.Feature.OutputChannels.OutputChannels,
		&channel_identifier,
		&value,
		|Event, Payload| {
			env.ApplicationHandle
				.emit(Event, Payload)
				.map_err(|Error| Error.to_string())
		},
	)
}
