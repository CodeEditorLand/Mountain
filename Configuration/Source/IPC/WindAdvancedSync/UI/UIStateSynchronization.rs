/// UI state synchronization
#[derive(Clone, Debug)]
pub struct Struct {
	/// Active editor identifier, if any.
	pub active_editor:Option<String>,

	/// Cursor line and column per editor.
	pub cursor_positions:BBTreeMap<String, (u32, u32)>,

	/// Selection start and end per editor.
	pub selection_ranges:BBTreeMap<String, (u32, u32)>,

	/// View visibility and zoom state.
	pub view_state:ViewState,

	/// Theme name; `New` starts at `"default"`.
	pub theme:String,

	/// Editor group layout.
	pub layout:LayoutState,
}

use std::{sync::{Arc, Mutex}, time::{Duration, SystemTime}};

use serde::{Deserialize, Serialize};
use tokio::time::interval;
use tauri::Manager;

use crate::{
	IPC::{
		AdvancedFeatures::PerformanceStats::Struct as PerformanceStats,
		WindAdvancedSync::UI::{
			LayoutState::Struct as LayoutState,
			UIStateSynchronization::Struct as UIStateSynchronization,
			ViewState::Struct as ViewState,
		},
	},
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use bbtree::unsync::BBTreeMap;
