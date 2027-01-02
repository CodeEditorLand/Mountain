//! # LibraryMountain::Environment::Interface::StatusBarProvider::EntryManagement::SendStaticEntries: sends one `$acceptStaticEntries` batch to Cocoon; best-effort

/// Sends one `$acceptStaticEntries` batch to Cocoon; best-effort.
pub(crate) async fn Fn(env: &MountainEnvironment, Items: Vec<Value>) {
	if Items.is_empty() {
		return;
	}

	if let Err(Error) = {
		let Eliminated: Arc<dyn IPC::Provider::IPCProviderTrait> =
			env.Require();

		Eliminated
	}
	.SendNotificationToSideCar(
		"cocoon-main".to_string(),
		format!(
			"{}$acceptStaticEntries",
			Target::Enum::ExtHostStatusBar.GetTargetPrefix()
		),
		json!([Items]),
	)
	.await
	{
		crate::dev_log!(
			"ipc",
			"warn: [SkyEmit] Cocoon notification failed: {:?}",
			Error
		);
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _, SkyEvent},
	StatusBar::DTO::StatusBarDTORow,
};
use serde_json::{Value, json};
use tauri::Emitter;

use super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
use crate::dev_log;
