//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::State::Filters::EnsureFilter: ensures a handle has an entry in the filter map (default: honor every kind)

/// Ensures a handle has an entry in the filter map (default: honor every kind).
pub(crate) fn Fn(State: &Arc<WatcherState>, Handle: &str) {
	if let Ok(mut Guard) = State.Filters.lock() {
		if !Guard.contains_key(Handle) {
			let _ = Guard.insert(Handle.to_string(), WatchFilter::default());
		}
	}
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
