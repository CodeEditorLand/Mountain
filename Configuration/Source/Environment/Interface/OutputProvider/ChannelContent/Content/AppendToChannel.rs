//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelContent::Content::AppendToChannel: appends text to an output channel

/// Appends text to an output channel.
/// Includes buffer size validation to prevent memory exhaustion.
pub(crate) async fn Fn(
	env: &crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier: String,

	value: String,
) -> Result<(), Error_Common::ErrorCommon> {
	dev_log!(
		"output",
		"[OutputProvider] Appending to channel: '{}'",
		channel_identifier
	);

	// Validate input size to prevent memory exhaustion
	if value.len() > 1_048_576 {
		// 1MB limit per append
		return Err(Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "Value".into(),
			Reason: "Append value exceeds maximum size of 1MB".into(),
		});
	}

	let Emit = |Event: &str, Payload: Value| -> Result<(), String> {
		env.ApplicationHandle
			.emit(Event, Payload)
			.map_err(|Error| Error.to_string())
	};

	#[cfg(not(feature = "ReactorOutput"))]
	let Result = AppendToChannel_With(
		&env.ApplicationState.Feature.OutputChannels.OutputChannels,
		&channel_identifier,
		&value,
		Emit,
	);

	#[cfg(feature = "ReactorOutput")]
	let Result = AppendToChannel_With(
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
use super::super::Operations::AppendToChannel_With::Fn as AppendToChannel_With;
