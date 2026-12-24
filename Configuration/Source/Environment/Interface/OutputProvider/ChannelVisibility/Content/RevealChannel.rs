//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelVisibility::Content::RevealChannel: leaf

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

use super::NotifyVisibleChannel::Fn as NotifyVisibleChannel;
use super::super::Operations::RevealChannel_With::Fn as RevealChannel_With;
/// Reveals an output channel in the UI.
pub(in crate::Environment::Interface::OutputProvider) async fn Fn(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier:String,

	preserve_focus:bool,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"output",
		"[OutputProvider] Revealing channel: '{}'",
		channel_identifier
	);

	let Result = RevealChannel_With(
		&env.ApplicationState.Feature.OutputChannels.OutputChannels,
		&channel_identifier,
		preserve_focus,
		|Event, Payload| {
			env.ApplicationHandle
				.emit(Event, Payload)
				.map_err(|Error| Error.to_string())
		},
	);

	if Result.is_ok()
		&& env
			.ApplicationState
			.Feature
			.OutputChannels
			.OutputChannels
			.contains_key(&channel_identifier)
	{
		NotifyVisibleChannel(env, Some(channel_identifier.as_str())).await;
	}

	Result
}
