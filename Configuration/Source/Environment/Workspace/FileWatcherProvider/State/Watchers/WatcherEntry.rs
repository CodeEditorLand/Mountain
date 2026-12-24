//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::State::Watchers::WatcherEntry: leaf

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
/// Internal entry tracked per registered watcher. The `Watcher` handle must
/// be kept alive for the lifetime of the registration; dropping it releases
/// the OS resources.
pub struct Struct {
	/// Live notify watcher; dropping it releases OS resources.
	pub(in crate::Environment::Workspace::FileWatcherProvider) Watcher:RecommendedWatcher,

	/// Last event time per `(path, kind)` for debouncing.
	pub(in crate::Environment::Workspace::FileWatcherProvider) LastSeen:HashMap<(PathBuf, &'static str), Instant>,

	/// Base root this watcher was registered for. Events outside this root are
	/// rejected by the forwarder as a defense-in-depth base-URI check.
	pub(in crate::Environment::Workspace::FileWatcherProvider) Root:PathBuf,
}
