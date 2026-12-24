//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewRuntime: WebviewRuntime

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewPerformance::Struct as WebviewPerformance;

/// Per-panel runtime state that is not part of the serialisable panel DTO.
#[derive(Clone, Default)]
pub struct Struct {
	/// Panel handle this runtime entry belongs to.
	pub Handle:String,

	/// Whether the content script is paused because the panel is hidden.
	pub Paused:bool,

	/// Whether the panel is in provider-level offline mode.
	pub Offline:bool,

	/// Optional explicit cluster name; `None` groups by extension/view type.
	pub Cluster:Option<String>,

	/// Custom URL schemes allowed in this panel's navigation policy.
	pub CustomProtocols:Vec<String>,

	/// Performance and activity counters for this panel.
	pub Performance:WebviewPerformance,

	/// Abort handle of the visibility monitor task, when one is running.
	pub Monitor:Option<tokio::task::AbortHandle>,
}
