//! # LibraryMountain::Environment::Interface::WindowProvider::QuickPick::EmitQuickPick: emits the live quick-pick session payload on `sky://quickpick/show`

/// Emits the live quick-pick session payload on `sky://quickpick/show`.
pub(crate) fn Fn(
	Environment: &MountainEnvironment,

	SessionID: u32,

	Stored: &Value,

	Visible: bool,
) {
	let mut Payload = Stored.clone();

	if let Some(Object) = Payload.as_object_mut() {
		Object.insert("id".to_string(), json!(SessionID));

		Object.insert("sessionId".to_string(), json!(SessionID));

		Object.insert("type".to_string(), json!("quickPick"));

		Object.insert("visible".to_string(), json!(Visible));
	}

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Environment.ApplicationHandle,
		SkyEvent::Enum::QuickPickShow.AsStr(),
		Payload,
	);
}

use Common::{
	Configuration::{DTO::Overrides, Provider::ConfigurationProvider as _},
	Error::Common as Error_Common,
	IPC::SkyEvent,
	Window,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;

use super::super::super::super::MountainEnvironment::{
	MountainEnvironment,
	SubscriptionProvider,
};
