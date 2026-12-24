


/// Change type for document modifications
#[derive(Clone, Copy, Debug)]
pub enum Enum {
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

use crate::IPC::WindAdvancedSync::Document::ChangeType::Enum as ChangeType;
