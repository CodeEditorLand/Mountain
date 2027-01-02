//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::State::Watchers::WatcherHandleKnown: whether `Handle` is a live primary, alias or deferred registration

/// Whether `Handle` is a live primary, alias or deferred registration.
pub(crate) fn Fn(State: &Arc<WatcherState>, Handle: &str) -> bool {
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
	super::super::super::super::MountainEnvironment::MountainEnvironment,
	WatcherState::WatchersWatcherState as WatcherState,
};
use crate::dev_log;
