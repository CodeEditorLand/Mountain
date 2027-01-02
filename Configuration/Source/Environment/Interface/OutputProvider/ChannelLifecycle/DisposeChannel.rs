//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelLifecycle::DisposeChannel: disposes of an output channel permanently

/// Disposes of an output channel permanently.
pub(crate) async fn Fn(
	env: &crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier: String,
) -> Result<(), Error_Common::ErrorCommon> {
	dev_log!(
		"output",
		"[OutputProvider] Disposing channel: '{}'",
		channel_identifier
	);

	#[cfg(not(feature = "ReactorOutput"))]
	env.ApplicationState
		.Feature
		.OutputChannels
		.OutputChannels
		.remove(&channel_identifier);

	#[cfg(feature = "ReactorOutput")]
	env.ApplicationState
		.Feature
		.OutputChannels
		.OutputChannels
		.Remove(&channel_identifier)
		.await;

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
			Error_Common::ErrorCommon::UserInterfaceInteraction {
				Reason: Error.to_string(),
			}
		})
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
