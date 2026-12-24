//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::Events::DeferWatcher: leaf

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
use super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;

use super::super::State::Deferred::DeferredPollInterval::Const as DeferredPollInterval;
use super::super::State::Deferred::DeferredWatcher::Struct as DeferredWatcher;
use super::super::State::Watchers::WatcherState::Struct as WatcherState;
use super::super::State::Filters::RemoveFilter::Fn as RemoveFilter;
/// Records an absent-path registration and starts a poller that re-arms it
/// once `Root` exists. Only the first deferred entry for `Handle` spawns a
/// poller; a repeated absent attempt reuses the existing one.
pub(in crate::Environment::Workspace::FileWatcherProvider) fn Fn(
	Environment:&MountainEnvironment,

	State:&Arc<WatcherState>,

	Handle:String,

	Root:PathBuf,

	IsRecursive:bool,

	Pattern:Option<String>,
) {
	let NewlyDeferred = match State.Deferred.lock() {
		Ok(mut Guard) => {
			Guard
				.insert(
					Handle.clone(),
					DeferredWatcher {
						IsRecursive,
						Pattern:Pattern.clone(),
						Root:Root.clone(),
					},
				)
				.is_none()
		},

		Err(_) => false,
	};

	if !NewlyDeferred {
		return;
	}

	let Environment = Environment.clone();

	let State = State.clone();

	tokio::spawn(async move {
		loop {
			tokio::time::sleep(DeferredPollInterval).await;

			let StillDeferred = State
				.Deferred
				.lock()
				.map(|Guard| Guard.contains_key(&Handle))
				.unwrap_or(false);

			if !StillDeferred {
				return;
			}

			if !Root.exists() {
				continue;
			}

			// Drop the deferred record before re-registering so a success
			// leaves no stale entry and a second absent failure re-records it.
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

			let ReArmed = Environment
				.RegisterWatcher(
					Handle.clone(),
					Root.clone(),
					IsRecursive,
					Pattern.clone(),
				)
				.await;

			if ReArmed.is_err() {
				RemoveFilter(&State, &Handle);
			}

			return;
		}
	});
}
