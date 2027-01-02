//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::Events::FileURIOf: builds a `file:` URI string for `Path`, falling back to the raw path when the URL conversion fails

/// Builds a `file:` URI string for `Path`, falling back to the raw path when
/// the URL conversion fails (Cocoon then converts it with `pathToFileURL`).
pub(crate) fn Fn(Path: &std::path::Path) -> String {
	match url::Url::from_file_path(Path) {
		Ok(URL) => URL.to_string(),

		Err(_) => Path.to_string_lossy().to_string(),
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
