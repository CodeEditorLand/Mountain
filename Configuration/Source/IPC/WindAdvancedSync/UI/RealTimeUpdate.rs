//! # LibraryMountain::IPC::WindAdvancedSync::UI::RealTimeUpdate: real-time update

/// Real-time update
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct UIRealTimeUpdate {
	/// Target name subscribers register under.
	pub Target: String,

	/// Serialized update payload.
	pub data: String,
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
		WindAdvancedSync::UI::RealTimeUpdate::UIRealTimeUpdate as RealTimeUpdate,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
