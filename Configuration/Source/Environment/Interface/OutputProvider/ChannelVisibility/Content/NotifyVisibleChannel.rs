//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelVisibility::Content::NotifyVisibleChannel: leaf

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
/// Tells the extension host which output channel is visible; best-effort.
pub(in crate::Environment::Interface::OutputProvider) async fn Fn(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier:Option<&str>,
) {
	let IPCProvider:Arc<dyn IPC::Provider::Trait> = env.Require();

	let Channel:Value = match channel_identifier {
		Some(Channel) => Value::String(Channel.to_string()),

		None => Value::Null,
	};

	if let Err(Error) = IPCProvider
		.SendNotificationToSideCar(
			"cocoon-main".to_string(),
			format!(
				"{}$setVisibleChannel",
				Target::Enum::ExtHostOutputService.GetTargetPrefix()
			),
			json!([Channel]),
		)
		.await
	{
		dev_log!(
			"output",
			"warn: [OutputProvider] $setVisibleChannel notification failed: \
			 {:?}",
			Error
		);
	}
}
