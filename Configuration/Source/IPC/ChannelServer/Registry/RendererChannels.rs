
use serde_json::Value;


use crate::Transport::RendererAdapter::{
	Operations::DispatchRendererMethod,
	Contract::RendererTransport::Trait as RendererTransport,
};

use crate::IPC::ChannelServer::StorageChannel;


/// Channels the vanilla workbench registers on its own process side
/// (`registerChannel`); Mountain never serves them as a server, so the
/// requested-channel gate accepts them as renderer-owned.
pub const Const:&[(&str, &str)] = &[(
	"extensionRecommendationNotification",
	"renderer registers it on the shared-process service (extension \
		 recommendation notifications)",
)];
