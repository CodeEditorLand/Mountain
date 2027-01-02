//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::State::Filters::WatchFilter::Ignores: whether `Kind` is suppressed by this registration's ignore flags

impl WatchFilter {
	/// Whether `Kind` is suppressed by this registration's ignore flags.
	pub fn Ignores(
		&self,

		Kind: &Common::FileSystem::Watcher::EventKind::WatcherEventKindEnum,
	) -> bool {
		match Kind {
			Common::FileSystem::Watcher::EventKind::WatcherEventKindEnum::Create => {
				self.IgnoreCreate
			},

			Common::FileSystem::Watcher::EventKind::WatcherEventKindEnum::Change => {
				self.IgnoreChange
			},

			Common::FileSystem::Watcher::EventKind::WatcherEventKindEnum::Delete => {
				self.IgnoreDelete
			},
		}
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

use super::{
	super::super::super::super::super::MountainEnvironment::MountainEnvironment,
	FiltersWatchFilter as WatchFilter,
};
use crate::dev_log;
