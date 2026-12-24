//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::Events::NormalizedPathText: leaf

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
/// Normalizes a path for textual base-root comparison (separators, Windows
/// extended-length prefixes and UNC spelling).
pub(in crate::Environment::Workspace::FileWatcherProvider) fn Fn(Path:&std::path::Path) -> String {
	let mut Text = Path.to_string_lossy().replace('\\', "/");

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
