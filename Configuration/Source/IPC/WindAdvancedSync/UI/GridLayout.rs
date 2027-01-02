//! # LibraryMountain::IPC::WindAdvancedSync::UI::GridLayout: UI grid layout with row count, column count and cell size

/// Grid layout
#[derive(Clone, Debug)]
pub struct UIGridLayout {
	/// Grid row count.
	pub rows: u32,

	/// Grid column count.
	pub columns: u32,

	/// Cell width in pixels.
	pub cell_width: u32,

	/// Cell height in pixels.
	pub cell_height: u32,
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
		WindAdvancedSync::UI::GridLayout::UIGridLayout as GridLayout,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
