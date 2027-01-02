//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::State::Filters::RemoveFilter: removes the filter entry for a disposed handle

/// Removes the filter entry for a disposed handle.
pub(crate) fn Fn(State: &Arc<WatcherState>, Handle: &str) {
	if let Ok(mut Guard) = State.Filters.lock() {
		let _ = Guard.remove(Handle);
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

use super::super::{
	super::super::super::MountainEnvironment::MountainEnvironment,
	Watchers::WatcherState::WatchersWatcherState as WatcherState,
};
use crate::dev_log;
