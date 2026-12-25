pub mod Lifecycle;

pub mod Document;

pub mod Update;

/// Advanced Wind synchronization features
#[derive(Clone)]
pub struct Struct {
	pub(in crate::IPC::WindAdvancedSync) runtime:Arc<ApplicationRunTime>,

	pub(in crate::IPC::WindAdvancedSync) document_sync:
		Arc<Mutex<DocumentSynchronization>>,

	pub(in crate::IPC::WindAdvancedSync) ui_state_sync:
		Arc<Mutex<UIStateSynchronization>>,

	pub(in crate::IPC::WindAdvancedSync) real_time_updates:
		Arc<Mutex<RealTimeUpdateManager>>,

	pub(in crate::IPC::WindAdvancedSync) performance_stats:
		Arc<Mutex<PerformanceStats>>,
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
		WindAdvancedSync::{
			Document::{
				DocumentChange::Struct as DocumentChange,
				DocumentSynchronization::Struct as DocumentSynchronization,
				SyncState::Enum as SyncState,
				SyncStatus::Struct as SyncStatus,
				SynchronizedDocument::Struct as SynchronizedDocument,
			},
			Operations::{
				ApplyDocumentChange,
				BroadcastRealTimeUpdates,
				BroadcastUpdates,
				CalculateSyncStatus,
				CheckForConflicts,
				New,
				StartPerformanceMonitoring,
				StartSyncTask,
				SynchronizeDocuments,
				UpdateSyncStatus,
			},
			UI::{
				RealTimeUpdate::Struct as RealTimeUpdate,
				RealTimeUpdateManager::Struct as RealTimeUpdateManager,
				UIStateSynchronization::Struct as UIStateSynchronization,
				WindAdvancedSync::Struct as WindAdvancedSync,
			},
		},
	},
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
