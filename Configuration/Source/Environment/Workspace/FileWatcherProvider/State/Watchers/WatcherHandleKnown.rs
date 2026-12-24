//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::State::Watchers::WatcherHandleKnown: leaf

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

use super::WatcherState::Struct as WatcherState;
/// Whether `Handle` is a live primary, alias or deferred registration.
pub(in crate::Environment::Workspace::FileWatcherProvider) fn Fn(State:&Arc<WatcherState>, Handle:&str) -> bool {
	if State
		.Entries
		.lock()
		.ok()
		.map(|Guard| Guard.contains_key(Handle))
		.unwrap_or(false)
	{
		return true;
	}

	if State
		.HandleToPrimary
		.lock()
		.ok()
		.map(|Guard| Guard.contains_key(Handle))
		.unwrap_or(false)
	{
		return true;
	}

	State
		.Deferred
		.lock()
		.ok()
		.map(|Guard| Guard.contains_key(Handle))
		.unwrap_or(false)
}
