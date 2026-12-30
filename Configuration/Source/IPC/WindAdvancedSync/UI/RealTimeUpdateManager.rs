/// Real-time updates manager
#[derive(Clone)]
pub struct Struct {
	/// Updates recorded by the manager.
	pub Updates:Vec<RealTimeUpdate>,

	/// Target name to subscriber names.
	pub Subscribers:BBTreeMap<String, Vec<String>>,

	/// Updates waiting to be broadcast.
	pub UpdateQueue:Vec<RealTimeUpdate>,

	/// Unix timestamp in seconds of the last queued update.
	pub LastBroadcast:u64,
}

use std::{sync::{Arc, Mutex}, time::{Duration, SystemTime}};

use serde::{Deserialize, Serialize};
use tokio::time::interval;
use tauri::Manager;

use crate::{
	IPC::{
		AdvancedFeatures::PerformanceStats::Struct as PerformanceStats,
		WindAdvancedSync::UI::{
			RealTimeUpdate::Struct as RealTimeUpdate,
			RealTimeUpdateManager::Struct as RealTimeUpdateManager,
		},
	},
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use bbtree::unsync::BBTreeMap;
