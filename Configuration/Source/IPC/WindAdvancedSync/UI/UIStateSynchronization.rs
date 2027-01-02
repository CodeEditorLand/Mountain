//! # LibraryMountain::IPC::WindAdvancedSync::UI::UIStateSynchronization: UI state synchronization

/// UI state synchronization
#[derive(Clone, Debug)]
pub struct UIUIStateSynchronization {
	/// Active editor identifier, if any.
	pub active_editor: Option<String>,

	/// Cursor line and column per editor.
	pub cursor_positions: BBTreeMap<String, (u32, u32)>,

	/// Selection start and end per editor.
	pub selection_ranges: BBTreeMap<String, (u32, u32)>,

	/// View visibility and zoom state.
	pub view_state: ViewState,

	/// Theme name; `New` starts at `"default"`.
	pub theme: String,

	/// Editor group layout.
	pub layout: LayoutState,
}

use std::{
	sync::{Arc, Mutex},
	time::{Duration, SystemTime},
};

use serde::{Deserialize, Serialize};
use tokio::time::interval;
use tauri::Manager;
use bbtree::unsync::BBTreeMap;

use crate::{
	IPC::{
		AdvancedFeatures::PerformanceStats::AdvancedFeaturesPerformanceStats as PerformanceStats,
		WindAdvancedSync::UI::{
			LayoutState::UILayoutState as LayoutState,
			UIStateSynchronization::UIUIStateSynchronization as UIStateSynchronization,
			ViewState::UIViewState as ViewState,
		},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
