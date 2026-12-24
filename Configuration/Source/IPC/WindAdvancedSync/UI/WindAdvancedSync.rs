

pub mod Lifecycle;

pub mod Document;

pub mod Update;


/// Advanced Wind synchronization features
#[derive(Clone)]
pub struct Struct {
	pub(in crate::IPC::WindAdvancedSync) runtime:Arc<ApplicationRunTime>,

	pub(in crate::IPC::WindAdvancedSync) document_sync:Arc<Mutex<DocumentSynchronization>>,

	pub(in crate::IPC::WindAdvancedSync) ui_state_sync:Arc<Mutex<UIStateSynchronization>>,

	pub(in crate::IPC::WindAdvancedSync) real_time_updates:Arc<Mutex<RealTimeUpdateManager>>,

	pub(in crate::IPC::WindAdvancedSync) performance_stats:Arc<Mutex<PerformanceStats>>,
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

use crate::IPC::WindAdvancedSync::Document::SyncStatus::Struct as SyncStatus;

use crate::IPC::WindAdvancedSync::Document::SyncState::Enum as SyncState;

use crate::IPC::WindAdvancedSync::Document::SynchronizedDocument::Struct as SynchronizedDocument;

use crate::IPC::WindAdvancedSync::Document::DocumentChange::Struct as DocumentChange;

use crate::IPC::WindAdvancedSync::Document::DocumentSynchronization::Struct as DocumentSynchronization;

use crate::IPC::WindAdvancedSync::UI::RealTimeUpdate::Struct as RealTimeUpdate;

use crate::IPC::WindAdvancedSync::UI::RealTimeUpdateManager::Struct as RealTimeUpdateManager;

use crate::IPC::WindAdvancedSync::UI::UIStateSynchronization::Struct as UIStateSynchronization;

use crate::IPC::WindAdvancedSync::UI::WindAdvancedSync::Struct as WindAdvancedSync;

use crate::IPC::WindAdvancedSync::Operations::{
	ApplyDocumentChange, BroadcastRealTimeUpdates, BroadcastUpdates,
	CalculateSyncStatus, CheckForConflicts, New, StartPerformanceMonitoring,
	StartSyncTask, SynchronizeDocuments, UpdateSyncStatus,
};
