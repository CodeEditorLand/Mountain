//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelVisibility::Types::ChannelsState: the shared channel map owned by `OutputChannelState`

/// The shared channel map owned by `OutputChannelState`.
#[cfg(not(feature = "ReactorOutput"))]
pub(crate) type TypesChannelsStateTypeType =
	Arc<BBTreeMap<String, OutputChannelStateDTO>>;

/// `ReactorOutput` mode: handle to the output channels reactor.
#[cfg(feature = "ReactorOutput")]
pub(crate) type TypesChannelsStateTypeType =
	crate::ApplicationState::State::FeatureState::Surface::OutputChannels::Reactor::Handle::Handle;

use std::sync::Arc;

use bbtree::BBTreeMap;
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
