//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationData: DecorationData

/// A single file/folder decoration: badge letter, tooltip, color hint.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Single character badge shown in the explorer (e.g. "M" for modified).
	pub Badge:Option<String>,

	/// Tooltip text displayed on hover.
	pub Tooltip:Option<String>,

	/// Color hint for the item label (theme color ID, e.g.
	/// "gitDecoration.modifiedResourceForeground").
	pub Color:Option<String>,

	/// Whether to propagate the badge to parent folders.
	pub Propagate:Option<bool>,
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use serde_json::Value;
use crate::dev_log;
