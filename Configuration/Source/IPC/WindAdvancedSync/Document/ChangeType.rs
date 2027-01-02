//! # LibraryMountain::IPC::WindAdvancedSync::Document::ChangeType: change type for document modifications

/// Change type for document modifications
#[derive(Clone, Copy, Debug)]
pub enum DocumentChangeType {
	/// Replace existing content.
	Update,

	/// Insert new content.
	Insert,

	/// Remove content.
	Delete,

	/// Relocate content.
	Move,

	/// Any change kind outside the four above.
	Other,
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
		WindAdvancedSync::Document::ChangeType::DocumentChangeType as ChangeType,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
