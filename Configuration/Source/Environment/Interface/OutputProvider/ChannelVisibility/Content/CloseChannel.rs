//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelVisibility::Content::CloseChannel: leaf

use std::sync::Arc;
use bbtree::BBTreeMap;
use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::Trait as _, SkyEvent},
};
use serde_json::{Value, json};
use tauri::Emitter;
use crate::{
	ApplicationState::DTO::Surface::OutputChannelStateDTO::Struct as OutputChannelStateDTO,
	Environment::Utility,
	dev_log,
};

use super::super::Operations::VisibleChannelOf::Fn as VisibleChannelOf;
use super::NotifyVisibleChannel::Fn as NotifyVisibleChannel;
use super::super::Operations::CloseChannel_With::Fn as CloseChannel_With;
/// Closes the view of an output channel in the UI. Hides the channel
/// (mutates `IsVisible` in `ApplicationState`) and emits a Sky event
/// so the renderer can collapse the panel; the channel itself stays
/// in state with its buffered lines so a later `reveal` can re-open
/// it without losing content. To remove the channel entirely, use
/// `DisposeChannel` instead.
pub(in crate::Environment::Interface::OutputProvider) async fn Fn(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier:String,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"output",
		"[OutputProvider] Closing channel: '{}'",
		channel_identifier
	);

	let Result = CloseChannel_With(
		&env.ApplicationState.Feature.OutputChannels.OutputChannels,
		&channel_identifier,
		|Event, Payload| {
			env.ApplicationHandle
				.emit(Event, Payload)
				.map_err(|Error| Error.to_string())
		},
	);

	if Result.is_ok() {
		let Visible = VisibleChannelOf(
			&env.ApplicationState.Feature.OutputChannels.OutputChannels,
		);

		NotifyVisibleChannel(env, Visible.as_deref()).await;
	}

	Result
}
