//! # LibraryMountain::Environment::Interface::WebviewProvider::Messaging::Types::WebviewMessageContext: webview message handler context

/// Webview message handler context
pub(crate) struct TypesWebviewMessageContextRow {
	/// Webview window handle.
	pub(crate) Handle: String,

	/// Sidecar that owns the extension host.
	pub(crate) SideCarIdentifier: Option<String>,

	/// Pending response senders keyed by message identifier.
	pub(crate) PendingResponses:
		BBTreeMap<String, tokio::sync::oneshot::Sender<Value>>,
}

use Common::{Error::Common as Error_Common, IPC::SkyEvent};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{Emitter, Listener, Manager};
use bbtree::unsync::BBTreeMap;

use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
