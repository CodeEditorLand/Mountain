/// Document change
#[derive(Clone, Debug)]
pub struct Struct {

	/// Identifier of this change.
	pub change_id:String,

	/// Document the change applies to.
	pub document_id:String,

	/// Kind of modification.
	pub change_type:ChangeType,

	/// Optional replacement content.
	pub content:Option<String>,

	/// Whether `ApplyDocumentChange` has marked the change applied.
	pub applied:bool,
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
	IPC::{
		AdvancedFeatures::PerformanceStats::Struct as PerformanceStats,
		WindAdvancedSync::Document::{
			ChangeType::Enum as ChangeType,
			DocumentChange::Struct as DocumentChange,
		},
	},
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
