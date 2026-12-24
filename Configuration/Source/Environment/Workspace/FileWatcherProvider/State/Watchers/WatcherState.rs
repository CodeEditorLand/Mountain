//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::State::Watchers::WatcherState: leaf

/// Lazily-initialised process-wide state for file watching. Instances of the
/// event-forwarder task are singletons keyed on the MountainEnvironment
/// handle. Access through `WatcherState::Get`.
pub struct Struct {
	/// Registered watcher entries keyed by handle.
	pub Entries:Arc<Mutex<BBTreeMap<String, WatcherEntry>>>,

	/// Bounded channel feeding the single event-forwarder task.
	pub EventSender:
		TokioMPSC::Sender<Common::FileSystem::Watcher::Event::Struct>,

	/// Maps `(root, recursive, pattern)` to the primary handle that owns
	/// the live OS watcher. Subsequent registrations matching the same
	/// triple are aliased to the primary; only the primary creates a
	/// notify::Watcher.
	pub DedupIndex:Arc<Mutex<BBTreeMap<DedupKey, String>>>,

	/// Reverse index: primary handle → all aliased handles. When the
	/// forwarder task gets an event for a primary, it fans the same
	/// event out to every aliased handle so each extension's
	/// `vscode.workspace.createFileSystemWatcher` callback fires once.
	pub Aliases:Arc<Mutex<BBTreeMap<String, Vec<String>>>>,

	/// Reverse lookup for unregister: any handle (primary or alias) →
	/// its primary. Lets `UnregisterWatcher` clean up alias entries
	/// without scanning the entire `Aliases` map.
	pub HandleToPrimary:Arc<Mutex<BBTreeMap<String, String>>>,

	/// Registrations whose root path was absent. Each entry owns at most one
	/// poller task that re-attempts `RegisterWatcher` when the path appears.
	pub Deferred:Arc<Mutex<BBTreeMap<String, DeferredWatcher>>>,

	/// Per-handle ignore flags (primary, alias and deferred registrations).
	/// Missing entries default to no ignore flags.
	pub Filters:Arc<Mutex<BBTreeMap<String, WatchFilter>>>,
}

pub mod Get;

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

use super::super::Deferred::DeferredWatcher::Struct as DeferredWatcher;
use super::WatcherEntry::Struct as WatcherEntry;
use super::super::Filters::WatchFilter::Struct as WatchFilter;
use super::DedupKey::Type as DedupKey;
