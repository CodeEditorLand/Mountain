//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync: typed per-aggregate sync reactors (only compiled under `ReactorWindSync`)

pub mod Lifecycle;

pub mod Document;

pub mod Update;

/// Typed per-aggregate sync reactors (only compiled under `ReactorWindSync`).
#[cfg(feature = "ReactorWindSync")]
pub mod Reactor;

/// Advanced Wind synchronization features
///
/// Default (`not(feature = "ReactorWindSync")`): the four aggregates live
/// behind `Arc<Mutex<...>>` holders and every operation locks them directly.
///
/// `ReactorWindSync`: each aggregate is owned by its own typed
/// `Reactor::Actor::Reactor` behind a cheaply cloneable `Handle`; reads borrow
/// immutable `Arc` snapshots published to `Reactor::Latest` and writes are
/// typed commands.
#[derive(Clone)]
pub struct UIWindAdvancedSync {
	pub(in crate::IPC::WindAdvancedSync) runtime: Arc<ApplicationRunTime>,

	#[cfg(not(feature = "ReactorWindSync"))]
	pub(in crate::IPC::WindAdvancedSync) document_sync:
		Arc<Mutex<DocumentSynchronization>>,

	#[cfg(not(feature = "ReactorWindSync"))]
	pub(in crate::IPC::WindAdvancedSync) ui_state_sync:
		Arc<Mutex<UIStateSynchronization>>,

	#[cfg(not(feature = "ReactorWindSync"))]
	pub(in crate::IPC::WindAdvancedSync) real_time_updates:
		Arc<Mutex<RealTimeUpdateManager>>,

	#[cfg(not(feature = "ReactorWindSync"))]
	pub(in crate::IPC::WindAdvancedSync) performance_stats:
		Arc<Mutex<PerformanceStats>>,

	#[cfg(feature = "ReactorWindSync")]
	pub(in crate::IPC::WindAdvancedSync) document_sync:
		Reactor::DocumentSync::Handle::Handle,

	#[cfg(feature = "ReactorWindSync")]
	pub(in crate::IPC::WindAdvancedSync) ui_state_sync:
		Reactor::UIState::Handle::Handle,

	#[cfg(feature = "ReactorWindSync")]
	pub(in crate::IPC::WindAdvancedSync) real_time_updates:
		Reactor::RealtimeUpdates::Handle::Handle,

	#[cfg(feature = "ReactorWindSync")]
	pub(in crate::IPC::WindAdvancedSync) performance_stats:
		Reactor::PerformanceStats::Handle::Handle,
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
		WindAdvancedSync::{
			Document::{
				DocumentChange::DocumentDocumentChange as DocumentChange,
				DocumentSynchronization::DocumentDocumentSynchronization as DocumentSynchronization,
				SyncState::DocumentSyncState as SyncState,
				SyncStatus::DocumentSyncStatus as SyncStatus,
				SynchronizedDocument::DocumentSynchronizedDocument as SynchronizedDocument,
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
				RealTimeUpdate::UIRealTimeUpdate as RealTimeUpdate,
				RealTimeUpdateManager::UIRealTimeUpdateManager as RealTimeUpdateManager,
				UIStateSynchronization::UIUIStateSynchronization as UIStateSynchronization,
				WindAdvancedSync::UIWindAdvancedSync as WindAdvancedSync,
			},
		},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
