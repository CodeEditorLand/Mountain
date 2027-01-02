//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::Events::MapEventKind: maps a `notify` event kind to the exposed watcher event kind

/// Maps a `notify` event kind to the exposed watcher event kind.
pub(crate) fn Fn(
	raw: &EventKind,
) -> Option<Common::FileSystem::Watcher::EventKind::WatcherEventKindEnum> {
	match raw {
		EventKind::Create(_) => {
			Some(Common::FileSystem::Watcher::EventKind::WatcherEventKindEnum::Create)
		},

		EventKind::Modify(_) => {
			Some(Common::FileSystem::Watcher::EventKind::WatcherEventKindEnum::Change)
		},

		EventKind::Remove(_) => {
			Some(Common::FileSystem::Watcher::EventKind::WatcherEventKindEnum::Delete)
		},

		// Access / Any / Other events are not exposed to extensions.
		_ => None,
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

use super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
