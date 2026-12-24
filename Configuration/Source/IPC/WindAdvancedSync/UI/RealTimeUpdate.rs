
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

use crate::IPC::WindAdvancedSync::UI::RealTimeUpdate::Struct as RealTimeUpdate;



/// Real-time update
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Struct {
	/// Target name subscribers register under.
	pub Target:String,

	/// Serialized update payload.
	pub data:String,
}
