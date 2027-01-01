//! # LibraryMountain::IPC::WindAdvancedSync::Operations::New: construct an empty sync state
//!
//! ## Contract
//!
//! - `Fn(runtime:Arc<ApplicationRunTime>) -> WindAdvancedSync`: returns a
//!   `WindAdvancedSync` with empty document, pending-change, subscriber,
//!   update-queue and cursor/selection maps, a zeroed `SyncStatus` and
//!   performance snapshot, theme `"default"`, a 1x1 grid of 100x100 cells and
//!   zoom `1.0` with sidebar, panel and status bar visible.
//! - `MUST` keep the `runtime` handle shared with the caller (mechanism: `Arc`
//!   clone).
//!
//! ## Limits
//!
//! - Does not seed subscribers, documents or editor groups.

/// Builds a `WindAdvancedSync` with empty containers and default UI state.
///
/// Under `ReactorWindSync` the same initial aggregates are wrapped in the four
/// per-aggregate reactor handles. `Handle::new` only builds the initial
/// snapshots and spawns nothing, so this remains safe outside a Tokio runtime.
pub(crate) fn Fn(runtime: Arc<ApplicationRunTime>) -> WindAdvancedSync {
	#[cfg(feature = "ReactorWindSync")]
	{
		WindAdvancedSync {
			document_sync: Reactor::DocumentSync::Handle::Handle::new(),

			performance_stats: Reactor::PerformanceStats::Handle::Handle::new(),

			real_time_updates: Reactor::RealtimeUpdates::Handle::Handle::new(),

			runtime: runtime.clone(),

			ui_state_sync: Reactor::UIState::Handle::Handle::new(),
		}
	}

	#[cfg(not(feature = "ReactorWindSync"))]
	WindAdvancedSync {
		document_sync: Arc::new(Mutex::new(DocumentSynchronization {
			last_sync_time: 0,
			pending_changes: BBTreeMap::new(),
			sync_status: SyncStatus {
				conflicted_documents: 0,
				last_sync_duration_ms: 0,
				offline_documents: 0,
				synced_documents: 0,
				total_documents: 0,
			},
			synchronized_documents: BBTreeMap::new(),
		})),

		performance_stats: Arc::new(Mutex::new(PerformanceStats {
			average_processing_time_ms: 0.0,
			connection_uptime: 0,
			error_count: 0,
			last_update: 0,
			peak_message_rate: 0,
			total_messages_received: 0,
			total_messages_sent: 0,
		})),

		real_time_updates: Arc::new(Mutex::new(RealTimeUpdateManager {
			LastBroadcast: 0,
			Subscribers: BBTreeMap::new(),
			UpdateQueue: Vec::new(),
			Updates: Vec::new(),
		})),

		runtime: runtime.clone(),

		ui_state_sync: Arc::new(Mutex::new(UIStateSynchronization {
			active_editor: None,
			cursor_positions: BBTreeMap::new(),
			layout: LayoutState {
				active_group: 0,
				editor_groups: Vec::new(),
				grid_layout: GridLayout {
					cell_height: 100,
					cell_width: 100,
					columns: 1,
					rows: 1,
				},
			},
			selection_ranges: BBTreeMap::new(),
			theme: "default".to_string(),
			view_state: ViewState {
				panel_visible: true,
				sidebar_visible: true,
				status_bar_visible: true,
				zoom_level: 1.0,
			},
		})),
	}
}

use std::sync::{Arc, Mutex};

use bbtree::unsync::BBTreeMap;

use crate::{
	IPC::{
		AdvancedFeatures::PerformanceStats::AdvancedFeaturesPerformanceStats as PerformanceStats,
		WindAdvancedSync::{
			Document::{
				DocumentSynchronization::DocumentDocumentSynchronization as DocumentSynchronization,
				SyncStatus::DocumentSyncStatus as SyncStatus,
			},
			UI::{
				GridLayout::UIGridLayout as GridLayout,
				LayoutState::UILayoutState as LayoutState,
				RealTimeUpdateManager::UIRealTimeUpdateManager as RealTimeUpdateManager,
				UIStateSynchronization::UIUIStateSynchronization as UIStateSynchronization,
				ViewState::UIViewState as ViewState,
				WindAdvancedSync::UIWindAdvancedSync as WindAdvancedSync,
			},
		},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
#[cfg(feature = "ReactorWindSync")]
use crate::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor;
