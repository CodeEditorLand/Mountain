


/// Grid layout
#[derive(Clone, Debug)]
pub struct Struct {
	/// Grid row count.
	pub rows:u32,

	/// Grid column count.
	pub columns:u32,

	/// Cell width in pixels.
	pub cell_width:u32,

	/// Cell height in pixels.
	pub cell_height:u32,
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

use crate::IPC::WindAdvancedSync::UI::GridLayout::Struct as GridLayout;
