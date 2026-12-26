//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelVisibility::Types::ChannelsState: leaf

/// The shared channel map owned by `OutputChannelState`.
#[cfg(not(feature = "ReactorOutput"))]
pub(crate) type Type = Arc<BBTreeMap<String, OutputChannelStateDTO>>;

/// `ReactorOutput` mode: handle to the output channels reactor.
#[cfg(feature = "ReactorOutput")]
pub(crate) type Type =
	crate::ApplicationState::State::FeatureState::Surface::OutputChannels::Reactor::Handle::Handle;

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
