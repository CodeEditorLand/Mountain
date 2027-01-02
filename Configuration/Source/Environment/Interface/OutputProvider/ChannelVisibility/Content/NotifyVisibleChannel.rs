//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelVisibility::Content::NotifyVisibleChannel: tells the extension host which output channel is visible; best-effort

/// Tells the extension host which output channel is visible; best-effort.
pub(crate) async fn Fn(
	env: &crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier: Option<&str>,
) {
	let IPCProvider: Arc<dyn IPC::Provider::IPCProviderTrait> = env.Require();

	let Channel: Value = match channel_identifier {
		Some(Channel) => Value::String(Channel.to_string()),

		None => Value::Null,
	};

	M!(IPCProvider
	.SendNotificationToSideCar(
		"cocoon-main".to_string(),

		format!(
			"{}$setVisibleChannel",

			Target::Enum::ExtHostOutputService.GetTargetPrefix()
		),

		json!([Channel]),
	)
	.await |> Best_Effort(|Error| dev_log!(
		"output",

		"warn: [OutputProvider] $setVisibleChannel notification failed: \
		 {:?}",
		Error
	)));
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
