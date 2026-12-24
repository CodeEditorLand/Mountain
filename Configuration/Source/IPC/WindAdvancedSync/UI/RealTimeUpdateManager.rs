


/// Real-time updates manager
pub struct Struct {
	/// Updates recorded by the manager.
	pub Updates:Vec<RealTimeUpdate>,

	/// Target name to subscriber names.
	pub Subscribers:HashMap<String, Vec<String>>,

	/// Updates waiting to be broadcast.
	pub UpdateQueue:Vec<RealTimeUpdate>,

	/// Unix timestamp in seconds of the last queued update.
	pub LastBroadcast:u64,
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

use crate::IPC::WindAdvancedSync::UI::RealTimeUpdate::Struct as RealTimeUpdate;

use crate::IPC::WindAdvancedSync::UI::RealTimeUpdateManager::Struct as RealTimeUpdateManager;
