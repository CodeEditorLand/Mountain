//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::State::Deferred::DeferredPollInterval: interval at which a deferred registration re-checks whether its root path exists

/// Interval at which a deferred registration re-checks whether its root path
/// exists.
pub(crate) const Const: Duration = Duration::from_millis(500);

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
