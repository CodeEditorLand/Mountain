//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::State::Filters::RemoveFilter: leaf

use std::{
	collections::HashMap,
	path::PathBuf,
	sync::{Arc, Mutex},
	time::{Duration, Instant},
};
use bbtree::unsync::BBTreeMap;
use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	FileSystem::Watcher::Trait as _,
	IPC,
	IPC::{Provider::Trait as _, SkyEvent},
};
use async_trait::async_trait;
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde_json::json;
use tokio::sync::mpsc as TokioMPSC;
use super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;

use super::super::Watchers::WatcherState::Struct as WatcherState;
/// Removes the filter entry for a disposed handle.
pub(in crate::Environment::Workspace::FileWatcherProvider) fn Fn(State:&Arc<WatcherState>, Handle:&str) {
	if let Ok(mut Guard) = State.Filters.lock() {
		let _ = Guard.remove(Handle);
	}
}
