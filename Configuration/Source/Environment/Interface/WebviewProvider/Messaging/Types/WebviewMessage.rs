//! # LibraryMountain::Environment::Interface::WebviewProvider::Messaging::Types::WebviewMessage: webview message envelope with identifier, type tag, payload, and source

/// Webview message envelope with identifier, type tag, payload, and source.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypesWebviewMessage {
	/// Unique identifier for this message.
	pub MessageIdentifier: String,

	/// Type tag for message routing and dispatch.
	pub MessageType: String,

	/// JSON payload content.
	pub Payload: Value,

	/// Optional source identifier (e.g. `host`).
	pub Source: Option<String>,
}

use Common::{Error::Common as Error_Common, IPC::SkyEvent};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{Emitter, Listener, Manager};

use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
