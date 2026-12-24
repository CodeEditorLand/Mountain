//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelContent::Content::ClearChannel: leaf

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

use super::super::Operations::ClearChannel_With::Fn as ClearChannel_With;
/// Clears all content from an output channel.
pub(in crate::Environment::Interface::OutputProvider) async fn Fn(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier:String,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"output",
		"[OutputProvider] Clearing channel: '{}'",
		channel_identifier
	);

	ClearChannel_With(
		&env.ApplicationState.Feature.OutputChannels.OutputChannels,
		&channel_identifier,
		|Event, Payload| {
			env.ApplicationHandle
				.emit(Event, Payload)
				.map_err(|Error| Error.to_string())
		},
	)
}
