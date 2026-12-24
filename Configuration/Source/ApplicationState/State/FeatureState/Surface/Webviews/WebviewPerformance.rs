//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewPerformance: WebviewPerformance

/// Performance and activity counters for one webview panel.
#[derive(Clone, Debug, Default)]
pub struct Struct {
	/// Creation time in unix milliseconds.
	pub CreatedAtMs:u64,

	/// First message received from the content script in unix milliseconds.
	pub FirstMessageAtMs:u64,

	/// Last activity (message, HTML or visibility change) in unix ms.
	pub LastActivityAtMs:u64,

	/// Messages received from the content script.
	pub MessagesReceived:u64,

	/// Messages posted to the content script.
	pub MessagesPosted:u64,

	/// Bytes of the last HTML set for the panel.
	pub HtmlBytes:u64,

	/// Number of visibility transitions observed.
	pub VisibilityChanges:u64,

	/// Total time spent paused, in milliseconds.
	pub PausedDurationMs:u64,

	/// Timestamp the current pause started, or 0 when not paused.
	pub PauseStartedAtMs:u64,
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO;
use crate::dev_log;
