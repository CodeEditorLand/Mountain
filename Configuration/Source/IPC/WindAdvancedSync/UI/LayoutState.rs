//! # LibraryMountain::IPC::WindAdvancedSync::UI::LayoutState: editor layout state

/// Editor layout state
#[derive(Clone, Debug)]
pub struct UILayoutState {
	/// Editor group identifiers.
	pub editor_groups: Vec<String>,

	/// Index of the active editor group.
	pub active_group: u32,

	/// Grid dimensions for the groups.
	pub grid_layout: GridLayout,
}

use std::{
	sync::{Arc, Mutex},
	time::{Duration, SystemTime},
};

use serde::{Deserialize, Serialize};
use tokio::time::interval;
use tauri::Manager;

use crate::{
	IPC::{
		AdvancedFeatures::PerformanceStats::AdvancedFeaturesPerformanceStats as PerformanceStats,
		WindAdvancedSync::UI::{
			GridLayout::UIGridLayout as GridLayout,
			LayoutState::UILayoutState as LayoutState,
		},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
