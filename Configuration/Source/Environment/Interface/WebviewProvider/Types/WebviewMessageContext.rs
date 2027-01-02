//! # LibraryMountain::Environment::Interface::WebviewProvider::Types::WebviewMessageContext: webview message handler context; unused here (`Messaging.rs` declares its own)

/// Webview message handler context; unused here (`Messaging.rs` declares its
/// own).
pub(crate) struct TypesWebviewMessageContextRowType {
	/// Webview window handle.
	pub(crate) Handle: String,

	/// Sidecar that owns the extension host.
	pub(crate) SideCarIdentifier: Option<String>,

	/// Pending response senders keyed by message identifier.
	pub(crate) PendingResponses:
		BBTreeMap<String, tokio::sync::oneshot::Sender<Value>>,
}

use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	Webview,
	Webview::Provider::WebviewProviderTrait as _,
};

use async_trait::async_trait;

use serde_json::Value;

use tauri::{Emitter, Manager};

use crate::Environment::MountainEnvironment::MountainEnvironment;

use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewProviderRegistration::WebviewsWebviewProviderRegistration as WebviewProviderRegistration;

use bbtree::unsync::BBTreeMap;
