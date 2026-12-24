


/// View state
#[derive(Clone, Debug)]
pub struct Struct {
	/// Zoom factor; `New` starts at 1.0.
	pub zoom_level:f32,

	/// Whether the sidebar is visible.
	pub sidebar_visible:bool,

	/// Whether the panel is visible.
	pub panel_visible:bool,

	/// Whether the status bar is visible.
	pub status_bar_visible:bool,
}

use std::{
	collections::HashMap,
	sync::{Arc, Mutex},
	time::{Duration, SystemTime},
};


use serde::{Deserialize, Serialize};

use tokio::time::interval;

use tauri::Manager;


use crate::{
	IPC::AdvancedFeatures::PerformanceStats::Struct as PerformanceStats,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use crate::IPC::WindAdvancedSync::UI::ViewState::Struct as ViewState;
