//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelVisibility::Types::ChannelsState: leaf

/// The shared channel map owned by `OutputChannelState`.
pub(crate) type Type = Arc<BBTreeMap<String, OutputChannelStateDTO>>;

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
