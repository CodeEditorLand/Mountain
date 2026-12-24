//! # LibraryMountain::Environment::Interface::WebviewProvider::Runtime::RuntimeSnapshot: fn

use serde_json::{Value, json};
use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::State::FeatureState::Surface::Webviews::WebviewRuntime::Struct as WebviewRuntime,
	ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct as WebviewState,
	dev_log,
};

/// Serialises one runtime entry for `GetWebviewRuntime`.
pub(in crate::Environment::Interface::WebviewProvider) fn Fn(Runtime:&WebviewRuntime) -> Value {
	json!({
		"cluster": Runtime.Cluster.clone(),
		"customProtocols": Runtime.CustomProtocols.clone(),
		"handle": Runtime.Handle.clone(),
		"offline": Runtime.Offline,
		"paused": Runtime.Paused,
		"performance": {
			"createdAtMs": Runtime.Performance.CreatedAtMs,
			"firstMessageAtMs": Runtime.Performance.FirstMessageAtMs,
			"htmlBytes": Runtime.Performance.HtmlBytes,
			"lastActivityAtMs": Runtime.Performance.LastActivityAtMs,
			"messagesPosted": Runtime.Performance.MessagesPosted,
			"messagesReceived": Runtime.Performance.MessagesReceived,
			"pauseStartedAtMs": Runtime.Performance.PauseStartedAtMs,
			"pausedDurationMs": Runtime.Performance.PausedDurationMs,
			"visibilityChanges": Runtime.Performance.VisibilityChanges,
		},
	})
}
