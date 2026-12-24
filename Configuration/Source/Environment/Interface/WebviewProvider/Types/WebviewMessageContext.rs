//! # LibraryMountain::Environment::Interface::WebviewProvider::Types::WebviewMessageContext: leaf

use std::collections::HashMap;
use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	Webview,
	Webview::Provider::Trait as _,
};
use async_trait::async_trait;
use serde_json::Value;
use tauri::{Emitter, Manager};
use super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewProviderRegistration::Struct as WebviewProviderRegistration;
/// Webview message handler context; unused here (`Messaging.rs` declares its
/// own).
pub(in crate::Environment::Interface::WebviewProvider) struct Struct {
	/// Webview window handle.
	pub(in crate::Environment::Interface::WebviewProvider) Handle:String,

	/// Sidecar that owns the extension host.
	pub(in crate::Environment::Interface::WebviewProvider) SideCarIdentifier:Option<String>,

	/// Pending response senders keyed by message identifier.
	pub(in crate::Environment::Interface::WebviewProvider) PendingResponses:HashMap<String, tokio::sync::oneshot::Sender<Value>>,
}
