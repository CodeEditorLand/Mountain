//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelContent::Content::AppendToChannel: leaf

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

use super::super::Operations::AppendToChannel_With::Fn as AppendToChannel_With;
/// Appends text to an output channel.
/// Includes buffer size validation to prevent memory exhaustion.
pub(in crate::Environment::Interface::OutputProvider) async fn Fn(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier:String,

	value:String,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"output",
		"[OutputProvider] Appending to channel: '{}'",
		channel_identifier
	);

	// Validate input size to prevent memory exhaustion
	if value.len() > 1_048_576 {
		// 1MB limit per append
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"Value".into(),
			Reason:"Append value exceeds maximum size of 1MB".into(),
		});
	}

	AppendToChannel_With(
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
