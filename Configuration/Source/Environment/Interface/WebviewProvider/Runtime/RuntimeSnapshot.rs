//! # LibraryMountain::Environment::Interface::WebviewProvider::Runtime::RuntimeSnapshot: serialises one runtime entry for `GetWebviewRuntime`

/// Serialises one runtime entry for `GetWebviewRuntime`.
pub(crate) fn Fn(Runtime: &WebviewRuntime) -> Value {
	json!({
		"cluster": Runtime.Cluster.clone(),
		"customProtocols": Runtime.CustomProtocols.clone(),
		"handle": Runtime.Handle.clone(),
		"offline": Runtime.Offline,
		"paused": Runtime.Paused,
		"performance": {
			"createdAtMs": Runtime.Performance.CreatedAtMs,
			"firstMessageAtMs": Runtime.Performance.FirstMessageAtMs,
			"htmlBytes": Runtime.Performance.HTMLBytes,
			"lastActivityAtMs": Runtime.Performance.LastActivityAtMs,
			"messagesPosted": Runtime.Performance.MessagesPosted,
			"messagesReceived": Runtime.Performance.MessagesReceived,
			"pauseStartedAtMs": Runtime.Performance.PauseStartedAtMs,
			"pausedDurationMs": Runtime.Performance.PausedDurationMs,
			"visibilityChanges": Runtime.Performance.VisibilityChanges,
		},
	})
}

use serde_json::{Value, json};

use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::State::FeatureState::Surface::Webviews::{
		WebviewRuntime::WebviewsWebviewRuntime as WebviewRuntime,
		WebviewState::WebviewsWebviewState as WebviewState,
	},
	dev_log,
};
