//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::Events::MapEventKind: leaf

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
use super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
/// Maps a `notify` event kind to the exposed watcher event kind.
pub(in crate::Environment::Workspace::FileWatcherProvider) fn Fn(
	raw:&EventKind,
) -> Option<Common::FileSystem::Watcher::EventKind::Enum> {
	match raw {
		EventKind::Create(_) => {
			Some(Common::FileSystem::Watcher::EventKind::Enum::Create)
		},

		EventKind::Modify(_) => {
			Some(Common::FileSystem::Watcher::EventKind::Enum::Change)
		},

		EventKind::Remove(_) => {
			Some(Common::FileSystem::Watcher::EventKind::Enum::Delete)
		},

		// Access / Any / Other events are not exposed to extensions.
		_ => None,
	}
}
