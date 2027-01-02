//! # LibraryMountain::Environment::Interface::WindowProvider::QuickPick::EmitInputBox: emits the live input-box session payload on `sky://input-box/show`

/// Emits the live input-box session payload on `sky://input-box/show`.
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

		Object.insert("type".to_string(), json!("inputBox"));

		Object.insert("visible".to_string(), json!(Visible));
	}

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Environment.ApplicationHandle,
		SkyEvent::Enum::InputBoxShow.AsStr(),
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
