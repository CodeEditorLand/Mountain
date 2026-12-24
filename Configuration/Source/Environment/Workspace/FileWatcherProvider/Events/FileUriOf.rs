//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::Events::FileUriOf: leaf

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
/// Builds a `file:` URI string for `Path`, falling back to the raw path when
/// the URL conversion fails (Cocoon then converts it with `pathToFileURL`).
pub(in crate::Environment::Workspace::FileWatcherProvider) fn Fn(Path:&std::path::Path) -> String {
	match url::Url::from_file_path(Path) {
		Ok(Url) => Url.to_string(),

		Err(_) => Path.to_string_lossy().to_string(),
	}
}
