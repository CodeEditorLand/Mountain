//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::State::Deferred::DeferredWatcher: A registration whose root path did not exist when it was requested

/// A registration whose root path did not exist when it was requested. The
/// deferred poller retries `RegisterWatcher` once the path appears.
#[derive(Clone)]
pub struct DeferredDeferredWatcher {
	/// Root path that was absent at registration time.
	pub Root: PathBuf,

	/// Whether the eventual watcher should be recursive.
	pub IsRecursive: bool,

	/// Optional glob pattern for the eventual watcher.
	pub Pattern: Option<String>,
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

use super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
