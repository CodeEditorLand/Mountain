//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelContent::Content::ReplaceChannelContent: replaces the entire content of an output channel

/// Replaces the entire content of an output channel.
pub(crate) async fn Fn(
	env: &crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier: String,

	value: String,
) -> Result<(), Error_Common::ErrorCommon> {
	dev_log!(
		"output",
		"[OutputProvider] Replacing content of channel: '{}'",
		channel_identifier
	);

	let Emit = |Event: &str, Payload: Value| -> Result<(), String> {
		env.ApplicationHandle
			.emit(Event, Payload)
			.map_err(|Error| Error.to_string())
	};

	#[cfg(not(feature = "ReactorOutput"))]
	let Result = ReplaceChannel(
		&env.ApplicationState.Feature.OutputChannels.OutputChannels,
		&channel_identifier,
		&value,
		Emit,
	);

	#[cfg(feature = "ReactorOutput")]
	let Result = ReplaceChannel(
		&env.ApplicationState.Feature.OutputChannels.OutputChannels,
		&channel_identifier,
		&value,
		Emit,
	)
	.await;

	Result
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
use super::super::Operations::ReplaceChannel::Fn as ReplaceChannel;
