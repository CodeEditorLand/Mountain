//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::State::Filters::EnsureFilter: leaf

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

use super::WatchFilter::Struct as WatchFilter;
use super::super::Watchers::WatcherState::Struct as WatcherState;
/// Ensures a handle has an entry in the filter map (default: honor every kind).
pub(in crate::Environment::Workspace::FileWatcherProvider) fn Fn(State:&Arc<WatcherState>, Handle:&str) {
	if let Ok(mut Guard) = State.Filters.lock() {
		if !Guard.contains_key(Handle) {
			let _ = Guard.insert(Handle.to_string(), WatchFilter::default());
		}
	}
}
