//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelVisibility::Content::RevealChannel: reveals an output channel in the UI

/// Reveals an output channel in the UI.
pub(crate) async fn Fn(
	env: &crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier: String,

	preserve_focus: bool,
) -> Result<(), Error_Common::ErrorCommon> {
	dev_log!(
		"output",
		"[OutputProvider] Revealing channel: '{}'",
		channel_identifier
	);

	let Emit = |Event: &str, Payload: Value| -> Result<(), String> {
		env.ApplicationHandle
			.emit(Event, Payload)
			.map_err(|Error| Error.to_string())
	};

	#[cfg(not(feature = "ReactorOutput"))]
	let Result = RevealChannel_With(
		&env.ApplicationState.Feature.OutputChannels.OutputChannels,
		&channel_identifier,
		preserve_focus,
		Emit,
	);

	#[cfg(feature = "ReactorOutput")]
	let Result = RevealChannel_With(
		&env.ApplicationState.Feature.OutputChannels.OutputChannels,
		&channel_identifier,
		preserve_focus,
		Emit,
	)
	.await;

	#[cfg(not(feature = "ReactorOutput"))]
	let StillPresent = env
		.ApplicationState
		.Feature
		.OutputChannels
		.OutputChannels
		.contains_key(&channel_identifier);

	#[cfg(feature = "ReactorOutput")]
	let StillPresent = env
		.ApplicationState
		.Feature
		.OutputChannels
		.OutputChannels
		.Read(|Channels| Channels.contains_key(&channel_identifier));

	if Result.is_ok() && StillPresent {
		NotifyVisibleChannel(env, Some(channel_identifier.as_str())).await;
	}

	Result
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _, SkyEvent},
};
use serde_json::{Value, json};
use tauri::Emitter;

use crate::{
	ApplicationState::DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO as OutputChannelStateDTO,
	Environment::Utility,
	dev_log,
};
use super::{
	super::Operations::RevealChannel_With::Fn as RevealChannel_With,
	NotifyVisibleChannel::Fn as NotifyVisibleChannel,
};
