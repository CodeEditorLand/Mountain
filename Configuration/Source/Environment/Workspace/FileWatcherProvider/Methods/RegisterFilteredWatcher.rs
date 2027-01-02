//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::Methods::RegisterFilteredWatcher: registers a watcher and records its per-handle ignore flags before the first event can be delivered

impl MountainEnvironment {
	/// Registers a watcher and records its per-handle ignore flags before the
	/// first event can be delivered.
	///
	/// # Errors
	///
	/// Returns the same registration errors as
	/// `Common::FileSystem::Watcher::ContractWatcher::RegisterWatcher`.
	pub async fn RegisterFilteredWatcher(
		&self,

		Handle: String,

		Root: PathBuf,

		IsRecursive: bool,

		Pattern: Option<String>,

		Filter: WatchFilter,
	) -> Result<(), Error_Common::ErrorCommon> {
		let State = WatcherState::Get(self);

		// Record the filter before the trait registration so the forwarder
		// honors it from the first event. A re-armed deferred handle keeps
		// the caller's current options.
		if let Ok(mut Guard) = State.Filters.lock() {
			let _ = Guard.insert(Handle.clone(), Filter);
		}

		let RegistrationResult =
			<Self as Common::FileSystem::Watcher::ContractWatcher>::RegisterWatcher(
				self,

				Handle.clone(),

				Root,

				IsRecursive,

				Pattern,
			)
			.await;

		if RegistrationResult.is_err() && !WatcherHandleKnown(&State, &Handle) {
			RemoveFilter(&State, &Handle);
		}

		RegistrationResult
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
	super::super::MountainEnvironment::MountainEnvironment,
	State::{
		Filters::{
			RemoveFilter::Fn as RemoveFilter,
			WatchFilter::FiltersWatchFilter as WatchFilter,
		},
		Watchers::{
			WatcherHandleKnown::Fn as WatcherHandleKnown,
			WatcherState::WatchersWatcherState as WatcherState,
		},
	},
};
use crate::dev_log;
