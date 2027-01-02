//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::Events::NormalizedPathText: normalizes a path for textual base-root comparison (separators, Windows extended-length prefixes and UNC spelling)

/// Normalizes a path for textual base-root comparison (separators, Windows
/// extended-length prefixes and UNC spelling).
pub(crate) fn Fn(Path: &std::path::Path) -> String {
	let mut Text = Spatial::Path::Slash::Fn(&Path.to_string_lossy());

	// Windows extended-length prefixes (`\\?\C:\...` / `\\?\UNC\...`) are
	// normalized away so a canonicalized notify path still compares to the
	// caller's root.
	let Stripped = Text.strip_prefix("//?/").map(str::to_string);

	if let Some(Stripped) = Stripped {
		Text = if Stripped.starts_with("UNC/") {
			format!("//{}", Stripped.trim_start_matches("UNC/"))
		} else {
			Stripped
		};
	}

	Text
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
