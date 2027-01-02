//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelVisibility::Content::CloseChannel: closes the view of an output channel in the UI

/// Closes the view of an output channel in the UI. Hides the channel
/// (mutates `IsVisible` in `ApplicationState`) and emits a Sky event
/// so the renderer can collapse the panel; the channel itself stays
/// in state with its buffered lines so a later `reveal` can re-open
/// it without losing content. To remove the channel entirely, use
/// `DisposeChannel` instead.
pub(crate) async fn Fn(
	env: &crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier: String,
) -> Result<(), Error_Common::ErrorCommon> {
	dev_log!(
		"output",
		"[OutputProvider] Closing channel: '{}'",
		channel_identifier
	);

	let Emit = |Event: &str, Payload: Value| -> Result<(), String> {
		env.ApplicationHandle
			.emit(Event, Payload)
			.map_err(|Error| Error.to_string())
	};

	#[cfg(not(feature = "ReactorOutput"))]
	let Result = CloseChannel_With(
		&env.ApplicationState.Feature.OutputChannels.OutputChannels,
		&channel_identifier,
		Emit,
	);

	#[cfg(feature = "ReactorOutput")]
	let Result = CloseChannel_With(
		&env.ApplicationState.Feature.OutputChannels.OutputChannels,
		&channel_identifier,
		Emit,
	)
	.await;

	if Result.is_ok() {
		let Visible = VisibleChannelOf(
			&env.ApplicationState.Feature.OutputChannels.OutputChannels,
		);

		NotifyVisibleChannel(env, Visible.as_deref()).await;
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
	super::Operations::{
		CloseChannel_With::Fn as CloseChannel_With,
		VisibleChannelOf::Fn as VisibleChannelOf,
	},
	NotifyVisibleChannel::Fn as NotifyVisibleChannel,
};
