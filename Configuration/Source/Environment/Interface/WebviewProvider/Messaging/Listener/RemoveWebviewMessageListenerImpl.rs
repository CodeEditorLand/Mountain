//! # LibraryMountain::Environment::Interface::WebviewProvider::Messaging::Listener::RemoveWebviewMessageListenerImpl: leaf

use std::collections::HashMap;
use Common::{Error::Common as Error_Common, IPC::SkyEvent};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{Emitter, Listener, Manager};
use uuid::Uuid;
use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
/// Removes a message listener for a specific Webview.
/// Tauri's `listen` returns an unlisten closure; for simplicity we rely
/// on the webview window being destroyed (which drops all its listeners)
/// rather than storing the handle. Future work: store in a global map.
pub(in crate::Environment::Interface::WebviewProvider) async fn Fn(
	_env:&MountainEnvironment,

	handle:&str,
) {
	dev_log!(
		"extensions",
		"[WebviewProvider] Message listener unregistered for handle={}",
		handle
	);
}
