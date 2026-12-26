//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::State::Filters::WatchFilter::Ignores: leaf

impl WatchFilter {

	/// Whether `Kind` is suppressed by this registration's ignore flags.
	pub fn Ignores(
		&self,

		Kind:&Common::FileSystem::Watcher::EventKind::Enum,
	) -> bool {
		match Kind {
			Common::FileSystem::Watcher::EventKind::Enum::Create => {
				self.IgnoreCreate
			},

			Common::FileSystem::Watcher::EventKind::Enum::Change => {
				self.IgnoreChange
			},

			Common::FileSystem::Watcher::EventKind::Enum::Delete => {
				self.IgnoreDelete
			},
		}
	}
}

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

use super::{
	super::super::super::super::super::MountainEnvironment::MountainEnvironment,
	Struct as WatchFilter,
};

use crate::dev_log;
