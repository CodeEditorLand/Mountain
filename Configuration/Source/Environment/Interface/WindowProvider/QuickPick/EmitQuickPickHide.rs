//! # LibraryMountain::Environment::Interface::WindowProvider::QuickPick::EmitQuickPickHide: emits the hide/dispose payload on `sky://quickpick/hide`

/// Emits the hide/dispose payload on `sky://quickpick/hide`.
pub(crate) fn Fn(
	Environment: &MountainEnvironment,

	SessionID: u32,

	Stored: &Value,

	Dispose: bool,
) {
	let mut Payload = Stored.clone();

	if let Some(Object) = Payload.as_object_mut() {
		Object.insert("id".to_string(), json!(SessionID));

		Object.insert("sessionId".to_string(), json!(SessionID));

		Object.insert("type".to_string(), json!("quickPick"));

		Object.insert("visible".to_string(), json!(false));

		Object.insert("dispose".to_string(), json!(Dispose));
	}

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Environment.ApplicationHandle,
		SkyEvent::Enum::QuickPickHide.AsStr(),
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
