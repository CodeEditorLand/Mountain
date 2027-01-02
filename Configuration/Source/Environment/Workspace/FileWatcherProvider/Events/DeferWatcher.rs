//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::Events::DeferWatcher: records an absent-path registration and starts a poller that re-arms it once `Root` exists

/// Records an absent-path registration and starts a poller that re-arms it
/// once `Root` exists. Only the first deferred entry for `Handle` spawns a
/// poller; a repeated absent attempt reuses the existing one.
pub(crate) fn Fn(
	Environment: &MountainEnvironment,

	State: &Arc<WatcherState>,

	Handle: String,

	Root: PathBuf,

	IsRecursive: bool,

	Pattern: Option<String>,
) {
	if !(match State.Deferred.lock() {
		Ok(mut Guard) => {
			Guard
				.insert(
					Handle.clone(),
					DeferredWatcher {
						IsRecursive,
						Pattern: Pattern.clone(),
						Root: Root.clone(),
					},
				)
				.is_none()
		},

		Err(_) => false,
	}) {
		return;
	}

	let Environment = Environment.clone();

	let State = State.clone();

	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			loop {
				tokio::time::sleep(DeferredPollInterval).await;

				if !State
					.Deferred
					.lock()
					.map(|Guard| Guard.contains_key(&Handle))
					.unwrap_or(false)
				{
					return;
				}

				if !Root.exists() {
					continue;
				}

				// Drop the deferred record before re-registering so a success
				// leaves no stale entry and a second absent failure re-records
				// it.
				if let Ok(mut Guard) = State.Deferred.lock() {
					let _ = Guard.remove(&Handle);
				}

				dev_log!(
					"filewatcher",
					"[FileWatcherProvider] deferred watch path appeared; \
				 re-arming handle={} root={}",
					Handle,
					Root.display()
				);

				if Environment
					.RegisterWatcher(
						Handle.clone(),
						Root.clone(),
						IsRecursive,
						Pattern.clone(),
					)
					.await
					.is_err()
				{
					RemoveFilter(&State, &Handle);
				}

				return;
			}
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");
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
	super::super::MountainEnvironment::MountainEnvironment,
	State::{
		Deferred::{
			DeferredPollInterval::Const as DeferredPollInterval,
			DeferredWatcher::DeferredDeferredWatcher as DeferredWatcher,
		},
		Filters::RemoveFilter::Fn as RemoveFilter,
		Watchers::WatcherState::WatchersWatcherState as WatcherState,
	},
};
use crate::dev_log;
