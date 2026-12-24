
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

use crate::IPC::WindAdvancedSync::UI::GridLayout::Struct as GridLayout;

use crate::IPC::WindAdvancedSync::UI::LayoutState::Struct as LayoutState;



/// Editor layout state
#[derive(Clone, Debug)]
pub struct Struct {
	/// Editor group identifiers.
	pub editor_groups:Vec<String>,

	/// Index of the active editor group.
	pub active_group:u32,

	/// Grid dimensions for the groups.
	pub grid_layout:GridLayout,
}
