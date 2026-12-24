//! # LibraryMountain::Environment::Interface::WebviewProvider::Messaging::Types::WebviewMessageContext: leaf

use std::collections::HashMap;
use Common::{Error::Common as Error_Common, IPC::SkyEvent};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{Emitter, Listener, Manager};
use uuid::Uuid;
use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
/// Webview message handler context
pub(in crate::Environment::Interface::WebviewProvider::Support::Messaging) struct Struct {
	/// Webview window handle.
	pub(in crate::Environment::Interface::WebviewProvider::Support::Messaging) Handle:String,

	/// Sidecar that owns the extension host.
	pub(in crate::Environment::Interface::WebviewProvider::Support::Messaging) SideCarIdentifier:Option<String>,

	/// Pending response senders keyed by message identifier.
	pub(in crate::Environment::Interface::WebviewProvider::Support::Messaging) PendingResponses:HashMap<String, tokio::sync::oneshot::Sender<Value>>,
}
