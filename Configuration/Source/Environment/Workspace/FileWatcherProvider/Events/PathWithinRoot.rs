//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::Events::PathWithinRoot: leaf

/// Tolerant base-URI check: `Path` must equal `Root` or be below it. Relative
/// roots and non-absolute event paths are left to the OS watcher scope.
pub(crate) fn Fn(Root:&std::path::Path, Path:&std::path::Path) -> bool {

	if !Root.is_absolute() || !Path.is_absolute() {
		return true;
	}

	let RootText = NormalizedPathText(Root);

	let PathText = NormalizedPathText(Path);

	let (RootCmp, PathCmp) =
		if cfg!(any(target_os = "windows", target_os = "macos")) {
			(RootText.to_lowercase(), PathText.to_lowercase())
		} else {
			(RootText, PathText)
		};

	let RootTrimmed = RootCmp.trim_end_matches('/');

	if RootTrimmed.is_empty() {
		return PathCmp.starts_with('/');
	}

	if PathCmp == RootTrimmed {
		return true;
	}

	let Prefix = format!("{}/", RootTrimmed);

	PathCmp.starts_with(Prefix.as_str())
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
	super::super::super::MountainEnvironment::MountainEnvironment,
	NormalizedPathText::Fn as NormalizedPathText,
};

use crate::dev_log;
