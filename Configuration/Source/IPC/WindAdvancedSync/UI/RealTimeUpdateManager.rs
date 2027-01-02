//! # LibraryMountain::IPC::WindAdvancedSync::UI::RealTimeUpdateManager: real-time updates manager

/// Real-time updates manager
#[derive(Clone)]
pub struct UIRealTimeUpdateManager {
	/// Updates recorded by the manager.
	pub Updates: Vec<RealTimeUpdate>,

	/// Target name to subscriber names.
	pub Subscribers: BBTreeMap<String, Vec<String>>,

	/// Updates waiting to be broadcast.
	pub UpdateQueue: Vec<RealTimeUpdate>,

	/// Unix timestamp in seconds of the last queued update.
	pub LastBroadcast: u64,
}

use std::{
	sync::{Arc, Mutex},
	time::{Duration, SystemTime},
};

use serde::{Deserialize, Serialize};
use tokio::time::interval;
use tauri::Manager;
use bbtree::unsync::BBTreeMap;

use crate::{
	IPC::{
		AdvancedFeatures::PerformanceStats::AdvancedFeaturesPerformanceStats as PerformanceStats,
		WindAdvancedSync::UI::{
			RealTimeUpdate::UIRealTimeUpdate as RealTimeUpdate,
			RealTimeUpdateManager::UIRealTimeUpdateManager as RealTimeUpdateManager,
		},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
