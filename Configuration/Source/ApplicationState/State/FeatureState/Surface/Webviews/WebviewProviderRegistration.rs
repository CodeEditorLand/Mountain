//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewProviderRegistration: WebviewProviderRegistration

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO;
use crate::dev_log;

/// One registered webview view provider or panel serializer.
#[derive(Clone, Debug)]
pub struct Struct {
	/// Provider handle minted by Mountain or supplied by the extension host.
	pub Handle:u32,

	/// Cocoon sidecar that hosts the provider.
	pub Sidecar:String,

	/// Optional view-provider options (unused for panel serializers).
	pub Options:Option<Value>,
}
