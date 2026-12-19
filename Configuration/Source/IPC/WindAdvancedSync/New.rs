//! # Mountain::IPC::WindAdvancedSync::New
//!
//! ## What this is
//!
//! Constructs a `WindAdvancedSync` with empty document-sync, UI-state,
//! real-time-update and performance-stats containers (default theme
//! `"default"`, 1×1 grid, zoom 1.0).
//!
//! ## What it refuses
//!
//! - Nothing at this level: construction is infallible.

use std::{
	collections::HashMap,
	sync::{Arc, Mutex},
};

use crate::{
	IPC::{
		AdvancedFeatures::PerformanceStats::Struct as PerformanceStats,
		WindAdvancedSync::{
			DocumentSynchronization,
			GridLayout,
			LayoutState,
			RealTimeUpdateManager,
			SyncStatus,
			UIStateSynchronization,
			ViewState,
			WindAdvancedSync,
		},
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
};

pub(crate) fn Fn(runtime:Arc<ApplicationRunTime>) -> WindAdvancedSync {
	WindAdvancedSync {
		document_sync:Arc::new(Mutex::new(DocumentSynchronization {
			last_sync_time:0,
			pending_changes:HashMap::new(),
			sync_status:SyncStatus {
				conflicted_documents:0,
				last_sync_duration_ms:0,
				offline_documents:0,
				synced_documents:0,
				total_documents:0,
			},
			synchronized_documents:HashMap::new(),
		})),

		performance_stats:Arc::new(Mutex::new(PerformanceStats {
			average_processing_time_ms:0.0,
			connection_uptime:0,
			error_count:0,
			last_update:0,
			peak_message_rate:0,
			total_messages_received:0,
			total_messages_sent:0,
		})),

		real_time_updates:Arc::new(Mutex::new(RealTimeUpdateManager {
			LastBroadcast:0,
			Subscribers:HashMap::new(),
			UpdateQueue:Vec::new(),
			Updates:Vec::new(),
		})),

		runtime:runtime.clone(),

		ui_state_sync:Arc::new(Mutex::new(UIStateSynchronization {
			active_editor:None,
			cursor_positions:HashMap::new(),
			layout:LayoutState {
				active_group:0,
				editor_groups:Vec::new(),
				grid_layout:GridLayout {
					cell_height:100,
					cell_width:100,
					columns:1,
					rows:1,
				},
			},
			selection_ranges:HashMap::new(),
			theme:"default".to_string(),
			view_state:ViewState {
				panel_visible:true,
				sidebar_visible:true,
				status_bar_visible:true,
				zoom_level:1.0,
			},
		})),
		// mountain_ipc: Arc::new(MountainIPC::new(runtime)), // Module doesn't
		// exist
	}
}
