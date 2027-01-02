//! # LibraryMountain::IPC::WindAdvancedSync::Document::DocumentChange: document change record with its identifier, type, content and applied flag

/// Document change
#[derive(Clone, Debug)]
pub struct DocumentDocumentChange {
	/// Identifier of this change.
	pub change_id: String,

	/// Document the change applies to.
	pub document_id: String,

	/// Kind of modification.
	pub change_type: ChangeType,

	/// Optional replacement content.
	pub content: Option<String>,

	/// Whether `ApplyDocumentChange` has marked the change applied.
	pub applied: bool,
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
		WindAdvancedSync::Document::{
			ChangeType::DocumentChangeType as ChangeType,
			DocumentChange::DocumentDocumentChange as DocumentChange,
		},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
