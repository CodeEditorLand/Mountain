//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::State::Watchers::WatcherEntry: internal entry tracked per registered watcher

/// Internal entry tracked per registered watcher. The `Watcher` handle must
/// be kept alive for the lifetime of the registration; dropping it releases
/// the OS resources.
pub struct WatchersWatcherEntry {
	/// Live notify watcher; dropping it releases OS resources.
	pub(crate) Watcher: RecommendedWatcher,

	/// Last event time per `(path, kind)` for debouncing.
	pub(crate) LastSeen: BBTreeMap<(PathBuf, &'static str), Duration>,

	/// Base root this watcher was registered for. Events outside this root are
	/// rejected by the forwarder as a defense-in-depth base-URI check.
	pub(crate) Root: PathBuf,
}

use std::{
	path::PathBuf,
	sync::{Arc, Mutex},
	time::Duration,
};

use bbtree::unsync::BBTreeMap;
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

use super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
