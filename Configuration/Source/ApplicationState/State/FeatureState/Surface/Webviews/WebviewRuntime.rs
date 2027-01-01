//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewRuntime: WebviewRuntime

/// Per-panel runtime state that is not part of the serialisable panel DTO.
#[derive(Clone, Default)]
pub struct WebviewsWebviewRuntime {
	/// Panel handle this runtime entry belongs to.
	pub Handle: String,

	/// Whether the content script is paused because the panel is hidden.
	pub Paused: bool,

	/// Whether the panel is in provider-level offline mode.
	pub Offline: bool,

	/// Optional explicit cluster name; `None` groups by extension/view type.
	pub Cluster: Option<String>,

	/// Custom URL schemes allowed in this panel's navigation policy.
	pub CustomProtocols: Vec<String>,

	/// Performance and activity counters for this panel.
	pub Performance: WebviewPerformance,

	/// Abort handle of the visibility monitor task, when one is running.
	pub Monitor: Option<tokio::task::AbortHandle>,
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	ApplicationState::{
		DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO as WebviewStateDTO,
		State::FeatureState::Surface::Webviews::WebviewPerformance::WebviewsWebviewPerformance as WebviewPerformance,
	},
	dev_log,
};
