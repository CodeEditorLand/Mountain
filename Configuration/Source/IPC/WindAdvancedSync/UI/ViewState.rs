//! # LibraryMountain::IPC::WindAdvancedSync::UI::ViewState: UI view state with zoom level and sidebar, panel and status-bar visibility

/// View state
#[derive(Clone, Debug)]
pub struct UIViewState {
	/// Zoom factor; `New` starts at 1.0.
	pub zoom_level: f32,

	/// Whether the sidebar is visible.
	pub sidebar_visible: bool,

	/// Whether the panel is visible.
	pub panel_visible: bool,

	/// Whether the status bar is visible.
	pub status_bar_visible: bool,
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
		WindAdvancedSync::UI::ViewState::UIViewState as ViewState,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
