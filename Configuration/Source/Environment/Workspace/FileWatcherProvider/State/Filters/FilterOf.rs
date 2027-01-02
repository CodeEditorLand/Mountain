//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::State::Filters::FilterOf: reads the filter entry for a handle (default: honor every kind)

/// Reads the filter entry for a handle (default: honor every kind).
pub(crate) fn Fn(State: &Arc<WatcherState>, Handle: &str) -> WatchFilter {
	State
		.Filters
		.lock()
		.ok()
		.and_then(|Guard| Guard.get(Handle).copied())
		.unwrap_or_default()
}

use std::{
	path::PathBuf,
	sync::{Arc, Mutex},
	time::{Duration, Instant},
};

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	FileSystem::Watcher::ContractWatcher as _,
	IPC,
	IPC::{Provider::IPCProviderTrait as _, SkyEvent},
};
use async_trait::async_trait;
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde_json::json;
use tokio::sync::mpsc as TokioMPSC;

use super::{
	super::{
		super::super::super::MountainEnvironment::MountainEnvironment,
		Watchers::WatcherState::WatchersWatcherState as WatcherState,
	},
	WatchFilter::FiltersWatchFilter as WatchFilter,
};
use crate::dev_log;
