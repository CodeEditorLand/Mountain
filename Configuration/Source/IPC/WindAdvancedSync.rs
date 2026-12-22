//! # LibraryMountain::IPC::WindAdvancedSync: document and UI-state sync state
//!
//! ## Contract
//!
//! - `MUST` declare `SyncStatus`, `SyncState`, `ChangeType`,
//!   `SynchronizedDocument`, `DocumentChange`, `DocumentSynchronization`,
//!   `RealTimeUpdate`, `RealTimeUpdateManager`, `ViewState`, `GridLayout`,
//!   `LayoutState`, `UIStateSynchronization`, `WindAdvancedSync` and the child
//!   modules `ApplyDocumentChange`, `BroadcastRealTimeUpdates`,
//!   `BroadcastUpdates`, `CalculateSyncStatus`, `CheckForConflicts`, `New`,
//!   `StartPerformanceMonitoring`, `StartSyncTask`, `SynchronizeDocuments` and
//!   `UpdateSyncStatus`.
//! - `new(runtime:Arc<ApplicationRunTime>) -> WindAdvancedSync`: delegates to
//!   `New::Fn`.
//! - `initialize(&self) -> Result<(), String>`: starts the sync task and the
//!   performance monitor, then returns `Ok(())`.
//! - `AddDocument(&self, document_id:String, file_path:String) -> Result<(),
//!   String>`: stores a `Synced` document at version 1 with an empty
//!   `content_hash`.
//! - `SubscribeToUpdates(&self, Target:String, subscriber:String) -> Result<(),
//!   String>`: appends `subscriber` to `Target`'s list.
//! - `QueueUpdate(&self, update:RealTimeUpdate) -> Result<(), String>`: pushes
//!   `update` onto `UpdateQueue` and stamps `LastBroadcast` in seconds.
//! - `GetSyncStatus(&self) -> SyncStatus` and `GetCurrentUIState(&self) ->
//!   UIStateSynchronization`: clone the stored state.
//! - `StartSynchronization(self: Arc<Self>) -> Result<(), String>`: spawns the
//!   document-sync (`SynchronizeDocuments`), UI-state (`SynchronizeUIState`)
//!   and real-time update (`BroadcastRealTimeUpdates`) loops as background
//!   tasks and returns `Ok(())`.
//! - `RegisterCommands(_app:&mut tauri::App) -> Result<(), Box<dyn Error>>`:
//!   logs and returns `Ok(())` without registering a command.
//! - `InitializeWindAdvancedSync(app_handle:&tauri::AppHandle,
//!   runtime:Arc<ApplicationRunTime>) -> Result<(), String>`: manages a new
//!   `WindAdvancedSync` in app state and spawns `StartSynchronization`.
//! - `MUST` keep the `mountain_add_document_for_sync`,
//!   `mountain_get_sync_status` and `mountain_subscribe_to_updates` command
//!   names because Wind invokes them by that wire name.
//! - Refuses a missing `Arc<WindAdvancedSync>` in app state with
//!   `"WindAdvancedSync not found in application state"` (mechanism: `match` on
//!   `try_state`).
//!
//! ## Limits
//!
//! - The three sync loops run until the process exits; no stop handle is
//!   returned. `BroadcastRealTimeUpdates` is a no-op while no subscriber is
//!   registered, and `SynchronizeUIState` only re-reads Mountain's own UI state
//!   (Wind pushes UI state through the update queue).
//! - `RegisterCommands` registers nothing; the commands are registered by the
//!   Tauri handler list.
//! - A poisoned mutex is recovered by taking the inner guard (`Locked`), so a
//!   panic while locked does not surface as an error.
//! - `InitializeWindAdvancedSync` returns `Ok(())` even when the spawned
//!   `StartSynchronization` fails; the failure is only logged.
//!
//! Cohesive mechanism: the state types, `WindAdvancedSync`, the three Tauri
//! commands and `InitializeWindAdvancedSync` share one document, UI and
//! update state machine.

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
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

pub mod ApplyDocumentChange;

pub mod BroadcastRealTimeUpdates;

pub mod BroadcastUpdates;

pub mod CalculateSyncStatus;

pub mod CheckForConflicts;

pub mod New;

pub mod StartPerformanceMonitoring;

pub mod StartSyncTask;

pub mod SynchronizeDocuments;

pub mod UpdateSyncStatus;

/// Synchronization status
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct SyncStatus {

	/// Number of tracked documents.
	pub total_documents:u32,

	/// Documents in `SyncState::Synced`.
	pub synced_documents:u32,

	/// Documents in `SyncState::Conflicted`.
	pub conflicted_documents:u32,

	/// Documents in `SyncState::Offline`.
	pub offline_documents:u32,

	/// Last sync duration in milliseconds; `CalculateSyncStatus` leaves it
	/// `0`.
	pub last_sync_duration_ms:u64,
}

/// Document synchronization state
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SyncState {

	/// Changed locally and not yet synchronized.
	Modified,

	/// Matches the last synchronized version.
	Synced,

	/// Has an unresolved conflict.
	Conflicted,

	/// Its source is offline.
	Offline,
}

/// Change type for document modifications
#[derive(Clone, Copy, Debug)]
pub enum ChangeType {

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

/// Single synchronized document
#[derive(Clone, Debug)]
pub struct SynchronizedDocument {

	/// Stable document identifier and map key.
	pub document_id:String,

	/// Path of the synchronized file.
	pub file_path:String,

	/// Unix timestamp in seconds of the last modification.
	pub last_modified:u64,

	/// Hash of the synchronized content; empty for a newly added document.
	pub content_hash:String,

	/// Current synchronization state.
	pub sync_state:SyncState,

	/// Document version; `AddDocument` starts at 1.
	pub version:u32,
}

/// Document change
#[derive(Clone, Debug)]
pub struct DocumentChange {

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

/// Document synchronization state
pub struct DocumentSynchronization {

	/// Tracked documents keyed by document id.
	pub synchronized_documents:HashMap<String, SynchronizedDocument>,

	/// Queued changes per document id.
	pub pending_changes:HashMap<String, Vec<DocumentChange>>,

	/// Unix timestamp in seconds of the last sync tick.
	pub last_sync_time:u64,

	/// Aggregate status snapshot.
	pub sync_status:SyncStatus,
}

/// Real-time update
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct RealTimeUpdate {

	/// Target name subscribers register under.
	pub Target:String,

	/// Serialized update payload.
	pub data:String,
}

/// Real-time updates manager
pub struct RealTimeUpdateManager {

	/// Updates recorded by the manager.
	pub Updates:Vec<RealTimeUpdate>,

	/// Target name to subscriber names.
	pub Subscribers:HashMap<String, Vec<String>>,

	/// Updates waiting to be broadcast.
	pub UpdateQueue:Vec<RealTimeUpdate>,

	/// Unix timestamp in seconds of the last queued update.
	pub LastBroadcast:u64,
}

/// View state
#[derive(Clone, Debug)]
pub struct ViewState {

	/// Zoom factor; `New` starts at 1.0.
	pub zoom_level:f32,

	/// Whether the sidebar is visible.
	pub sidebar_visible:bool,

	/// Whether the panel is visible.
	pub panel_visible:bool,

	/// Whether the status bar is visible.
	pub status_bar_visible:bool,
}

/// Grid layout
#[derive(Clone, Debug)]
pub struct GridLayout {

	/// Grid row count.
	pub rows:u32,

	/// Grid column count.
	pub columns:u32,

	/// Cell width in pixels.
	pub cell_width:u32,

	/// Cell height in pixels.
	pub cell_height:u32,
}

/// Editor layout state
#[derive(Clone, Debug)]
pub struct LayoutState {

	/// Editor group identifiers.
	pub editor_groups:Vec<String>,

	/// Index of the active editor group.
	pub active_group:u32,

	/// Grid dimensions for the groups.
	pub grid_layout:GridLayout,
}

/// UI state synchronization
#[derive(Clone, Debug)]
pub struct UIStateSynchronization {

	/// Active editor identifier, if any.
	pub active_editor:Option<String>,

	/// Cursor line and column per editor.
	pub cursor_positions:HashMap<String, (u32, u32)>,

	/// Selection start and end per editor.
	pub selection_ranges:HashMap<String, (u32, u32)>,

	/// View visibility and zoom state.
	pub view_state:ViewState,

	/// Theme name; `New` starts at `"default"`.
	pub theme:String,

	/// Editor group layout.
	pub layout:LayoutState,
}

/// Advanced Wind synchronization features
#[derive(Clone)]
pub struct WindAdvancedSync {

	runtime:Arc<ApplicationRunTime>,

	document_sync:Arc<Mutex<DocumentSynchronization>>,

	ui_state_sync:Arc<Mutex<UIStateSynchronization>>,

	real_time_updates:Arc<Mutex<RealTimeUpdateManager>>,

	performance_stats:Arc<Mutex<PerformanceStats>>,
}

impl WindAdvancedSync {

	/// Create a new WindAdvancedSync instance
	pub fn new(runtime:Arc<ApplicationRunTime>) -> Self { New::Fn(runtime) }

	/// Initialize the synchronization service
	pub async fn initialize(&self) -> Result<(), String> {
		dev_log!("ipc", "Initializing Wind Advanced Sync service");

		// Start background synchronization task
		self.StartSyncTask().await;

		// Start performance monitoring
		self.StartPerformanceMonitoring().await;

		dev_log!("ipc", "Wind Advanced Sync service initialized successfully");

		Ok(())
	}

	/// Start background synchronization task
	async fn StartSyncTask(&self) { StartSyncTask::Fn(self).await }

	/// Start performance monitoring
	async fn StartPerformanceMonitoring(&self) {
		StartPerformanceMonitoring::Fn(self).await
	}

	/// Calculate synchronization status
	fn CalculateSyncStatus(
		documents:&HashMap<String, SynchronizedDocument>,
	) -> SyncStatus {
		CalculateSyncStatus::Fn(documents)
	}

	/// Logs the registration call; registers no commands.
	pub fn RegisterCommands(
		_app:&mut tauri::App,
	) -> Result<(), Box<dyn std::error::Error>> {
		dev_log!("ipc", "Registering Wind Advanced Sync IPC commands");

		Ok(())
	}
}

impl WindAdvancedSync {

	/// Spawns the document, UI-state and real-time update sync loops.
	pub async fn StartSynchronization(self: Arc<Self>) -> Result<(), String> {
		dev_log!(
			"ipc",

			"[WindAdvancedSync] Starting document/UI/update sync loops"
		);

		let Documents = self.clone();

		tokio::spawn(async move { Documents.SynchronizeDocuments().await });

		let Ui = self.clone();

		tokio::spawn(async move { Ui.SynchronizeUIState().await });

		let Updates = self.clone();

		tokio::spawn(async move { Updates.BroadcastRealTimeUpdates().await });

		Ok(())
	}

	/// Synchronize documents between Wind and Mountain
	async fn SynchronizeDocuments(&self) {
		SynchronizeDocuments::Fn(self).await
	}

	/// Synchronize UI state
	async fn SynchronizeUIState(&self) {
		let mut interval = interval(Duration::from_secs(1));

		loop {
			interval.tick().await;

			dev_log!(
				"ipc-verbose",

				"[WindAdvancedSync] Synchronizing UI state"
			);

			// Get UI state from Wind
			let ui_state = self.GetUIState().await;

			// Update Mountain's UI state
			match self.UpdateUIState(ui_state).await {
				Err(e) => {
					dev_log!(
						"ipc",

						"error: [WindAdvancedSync] Failed to update UI state: \
						 {}",
						e
					);
				},

				Ok(_) => {},
			}
		}
	}

	/// Broadcast real-time updates
	async fn BroadcastRealTimeUpdates(&self) {
		BroadcastRealTimeUpdates::Fn(self).await
	}

	/// Get pending document changes
	async fn GetPendingChanges(&self) -> Vec<DocumentChange> {
		M!(Locked(self.document_sync))
			.pending_changes
			.values()
			.flatten()
			.cloned()
			.collect()
	}

	/// Apply document change
	async fn ApplyDocumentChange(
		&self,

		change:DocumentChange,
	) -> Result<(), String> {
		ApplyDocumentChange::Fn(self, change).await
	}

	/// Checks `change` for a recent-modification or conflicted-state conflict.
	async fn CheckForConflicts(
		&self,

		change:&DocumentChange,
	) -> Result<(), String> {
		CheckForConflicts::Fn(self, change).await
	}

	/// Update sync status
	async fn UpdateSyncStatus(&self) { UpdateSyncStatus::Fn(self).await }

	/// Get UI state
	async fn GetUIState(&self) -> UIStateSynchronization {
		M!(Locked(self.ui_state_sync)).clone()
	}

	/// Update UI state
	async fn UpdateUIState(
		&self,

		ui_state:UIStateSynchronization,
	) -> Result<(), String> {
		let mut sync = M!(Locked(self.ui_state_sync));

		*sync = ui_state;

		Ok(())
	}

	/// Get pending updates
	async fn GetPendingUpdates(&self) -> Vec<RealTimeUpdate> {
		let mut updates = M!(Locked(self.real_time_updates));

		let pending = updates.UpdateQueue.clone();

		updates.UpdateQueue.clear();

		pending
	}

	/// Broadcast updates to subscribers
	async fn BroadcastUpdates(
		&self,

		updates:Vec<RealTimeUpdate>,
	) -> Result<(), String> {
		BroadcastUpdates::Fn(self, updates).await
	}

	/// Add document for synchronization
	pub async fn AddDocument(
		&self,

		document_id:String,

		file_path:String,
	) -> Result<(), String> {
		let mut sync = M!(Locked(self.document_sync));

		let document = SynchronizedDocument {
			content_hash:"".to_string(),

			document_id:document_id.clone(),

			file_path,

			last_modified:M!(Since(SystemTime::now())),

			sync_state:SyncState::Synced,

			version:1,
		};

		sync.synchronized_documents.insert(document_id, document);

		dev_log!("lifecycle", "Document added for synchronization");

		Ok(())
	}

	/// Subscribe to real-time updates
	pub async fn SubscribeToUpdates(
		&self,

		Target:String,

		subscriber:String,
	) -> Result<(), String> {
		let mut updates = M!(Locked(self.real_time_updates));

		let TargetClone = Target.clone();

		updates
			.Subscribers
			.entry(TargetClone.clone())
			.or_insert_with(Vec::new)
			.push(subscriber);

		dev_log!("lifecycle", "Subscriber added for target: {}", TargetClone);

		Ok(())
	}

	/// Queue real-time update
	pub async fn QueueUpdate(
		&self,

		update:RealTimeUpdate,
	) -> Result<(), String> {
		let mut updates = M!(Locked(self.real_time_updates));

		updates.UpdateQueue.push(update);

		updates.LastBroadcast = M!(Since(SystemTime::now()));

		dev_log!("ipc", "[WindAdvancedSync] Update queued");

		Ok(())
	}

	/// Get sync status
	pub async fn GetSyncStatus(&self) -> SyncStatus {
		M!(Locked(self.document_sync)).sync_status.clone()
	}

	/// Get UI state
	pub async fn GetCurrentUIState(&self) -> UIStateSynchronization {
		self.GetUIState().await
	}

	/// Clone sync for async tasks
	fn CloneSync(&self) -> WindAdvancedSync {
		WindAdvancedSync {
			document_sync:self.document_sync.clone(),

			performance_stats:self.performance_stats.clone(),

			real_time_updates:self.real_time_updates.clone(),

			runtime:self.runtime.clone(),

			ui_state_sync:self.ui_state_sync.clone(),
		}
	}
}

/// Tauri command to add document for synchronization
///
/// # Errors
/// Returns `"WindAdvancedSync not found in application state"` when the state
/// is absent, or the `AddDocument` error.
#[tauri::command]
pub async fn mountain_add_document_for_sync(
	app_handle:tauri::AppHandle,

	document_id:String,

	file_path:String,
) -> Result<(), String> {

	dev_log!("lifecycle", "Tauri command: add_document_for_sync");

	match app_handle.try_state::<Arc<WindAdvancedSync>>() {
		Some(sync) => sync.AddDocument(document_id, file_path).await,

		None => {
			Err("WindAdvancedSync not found in application state".to_string())
		},
	}
}

/// Tauri command to get sync status
///
/// # Errors
/// Returns `"WindAdvancedSync not found in application state"` when the state
/// is absent.
#[tauri::command]
pub async fn mountain_get_sync_status(
	app_handle:tauri::AppHandle,
) -> Result<SyncStatus, String> {

	dev_log!("lifecycle", "Tauri command: get_sync_status");

	match app_handle.try_state::<Arc<WindAdvancedSync>>() {
		Some(sync) => Ok(sync.GetSyncStatus().await),

		None => {
			Err("WindAdvancedSync not found in application state".to_string())
		},
	}
}

/// Tauri command to subscribe to updates
///
/// # Errors
/// Returns `"WindAdvancedSync not found in application state"` when the state
/// is absent, or the `SubscribeToUpdates` error.
#[tauri::command]
pub async fn mountain_subscribe_to_updates(
	app_handle:tauri::AppHandle,

	Target:String,

	subscriber:String,
) -> Result<(), String> {

	dev_log!("lifecycle", "Tauri command: subscribe_to_updates");

	match app_handle.try_state::<Arc<WindAdvancedSync>>() {
		Some(sync) => sync.SubscribeToUpdates(Target, subscriber).await,

		None => {
			Err("WindAdvancedSync not found in application state".to_string())
		},
	}
}

/// Initialize Wind advanced synchronization
pub fn InitializeWindAdvancedSync(
	app_handle:&tauri::AppHandle,

	runtime:Arc<ApplicationRunTime>,
) -> Result<(), String> {

	dev_log!("lifecycle", "Initializing Wind advanced synchronization");

	let sync = Arc::new(WindAdvancedSync::new(runtime));

	// Store in application state
	app_handle.manage(sync.clone());

	// Start synchronization
	let sync_clone = sync.clone();

	tokio::spawn(async move {
		match sync_clone.StartSynchronization().await {
			Err(e) => {
				dev_log!(
					"ipc",

					"error: [WindAdvancedSync] Failed to start \
					 synchronization: {}",
					e
				);
			},

			Ok(_) => {},
		}
	});

	Ok(())
}
