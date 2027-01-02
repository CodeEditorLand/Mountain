//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::State::Filters::WatchFilter: per-registration event-kind ignore flags carried from the watch request

/// Per-registration event-kind ignore flags carried from the watch request.
///
/// The vanilla extension host keeps its own `FileSystemWatcher` ignore flags
/// and does not send them through `$watch` for uncorrelated watchers; when a
/// caller does provide them (legacy `FileWatcher.Watch` / `Register` options,
/// workbench registrations, or the correlated `filter` bitmask) Mountain
/// carries and honors them before the IPC hop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FiltersWatchFilter {
	/// Suppress create events (`ignoreCreateEvents`).
	pub IgnoreCreate: bool,

	/// Suppress change events (`ignoreChangeEvents`).
	pub IgnoreChange: bool,

	/// Suppress delete events (`ignoreDeleteEvents`).
	pub IgnoreDelete: bool,
}

pub mod Ignores;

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

use super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
