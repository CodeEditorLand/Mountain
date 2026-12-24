//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelVisibility::Operations::VisibleChannelOf: leaf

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

use super::super::Types::ChannelsState::Type as ChannelsState;
/// Returns the first channel marked visible in `Channels`, if any.
pub(in crate::Environment::Interface::OutputProvider) fn Fn(Channels:&ChannelsState) -> Option<String> {
	Channels
		.range_cloned::<String, _>(..)
		.find(|(_, State)| State.IsVisible)
		.map(|(Identifier, _)| Identifier)
}
