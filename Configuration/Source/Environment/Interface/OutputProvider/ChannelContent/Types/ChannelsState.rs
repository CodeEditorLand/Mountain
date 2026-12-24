//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelContent::Types::ChannelsState: leaf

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
/// The shared channel map owned by `OutputChannelState`.
pub(in crate::Environment::Interface::OutputProvider::ChannelContent) type Type = Arc<BBTreeMap<String, OutputChannelStateDTO>>;
