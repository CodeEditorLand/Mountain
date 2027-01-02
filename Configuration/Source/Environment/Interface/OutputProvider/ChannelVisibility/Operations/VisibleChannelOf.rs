//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelVisibility::Operations::VisibleChannelOf: returns the first channel marked visible in `Channels`, if any

/// Returns the first channel marked visible in `Channels`, if any.
#[cfg(not(feature = "ReactorOutput"))]
pub(crate) fn Fn(Channels: &ChannelsState) -> Option<String> {
	Channels
		.range_cloned::<String, _>(..)
		.find(|(_, State)| State.IsVisible)
		.map(|(Identifier, _)| Identifier)
}

/// `ReactorOutput` mode: returns the first visible channel in the latest
/// snapshot, in ascending channel-id order like the default map.
#[cfg(feature = "ReactorOutput")]
pub(crate) fn Fn(Channels: &ChannelsState) -> Option<String> {
	Channels.Read(|Stored| {
		Stored
			.iter()
			.find(|(_, State)| State.IsVisible)
			.map(|(Identifier, _)| Identifier.clone())
	})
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
use super::super::Types::ChannelsState::TypesChannelsStateTypeType as ChannelsState;
