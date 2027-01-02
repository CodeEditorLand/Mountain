//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::State::Watchers::WatcherState: lazily-initialised process-wide state for file watching

/// Lazily-initialised process-wide state for file watching. Instances of the
/// event-forwarder task are singletons keyed on the MountainEnvironment
/// handle. Access through `WatcherState::Get`.
pub struct WatchersWatcherState {
	/// Registered watcher entries keyed by handle.
	pub Entries: Arc<Mutex<BBTreeMap<String, WatcherEntry>>>,

	/// Bounded channel feeding the single event-forwarder task.
	pub EventSender:
		TokioMPSC::Sender<Common::FileSystem::Watcher::Event::WatcherEventRow>,

	/// Maps `(root, recursive, pattern)` to the primary handle that owns
	/// the live OS watcher. Subsequent registrations matching the same
	/// triple are aliased to the primary; only the primary creates a
	/// notify::Watcher.
	pub DedupIndex: Arc<Mutex<BBTreeMap<DedupKey, String>>>,

	/// Reverse index: primary handle → all aliased handles. When the
	/// forwarder task gets an event for a primary, it fans the same
	/// event out to every aliased handle so each extension's
	/// `vscode.workspace.createFileSystemWatcher` callback fires once.
	pub Aliases: Arc<Mutex<BBTreeMap<String, Vec<String>>>>,

	/// Reverse lookup for unregister: any handle (primary or alias) →
	/// its primary. Lets `UnregisterWatcher` clean up alias entries
	/// without scanning the entire `Aliases` map.
	pub HandleToPrimary: Arc<Mutex<BBTreeMap<String, String>>>,

	/// Registrations whose root path was absent. Each entry owns at most one
	/// poller task that re-attempts `RegisterWatcher` when the path appears.
	pub Deferred: Arc<Mutex<BBTreeMap<String, DeferredWatcher>>>,

	/// Per-handle ignore flags (primary, alias and deferred registrations).
	/// Missing entries default to no ignore flags.
	pub Filters: Arc<Mutex<BBTreeMap<String, WatchFilter>>>,

	/// Shared monotonic clock used for the per-event debounce window.
	pub Clock: Hosted::Time::System_Clock::System_Clock,
}

pub mod Get;

use std::{
	path::PathBuf,
	sync::{Arc, Mutex},
	time::{Duration, Instant},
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

use super::{
	super::{
		super::super::super::MountainEnvironment::MountainEnvironment,
		Deferred::DeferredWatcher::DeferredDeferredWatcher as DeferredWatcher,
		Filters::WatchFilter::FiltersWatchFilter as WatchFilter,
	},
	DedupKey::WatchersDedupKey as DedupKey,
	WatcherEntry::WatchersWatcherEntry as WatcherEntry,
};
use crate::dev_log;
