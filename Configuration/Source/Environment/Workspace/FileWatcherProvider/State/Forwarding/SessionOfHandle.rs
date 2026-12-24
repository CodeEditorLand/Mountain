//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::State::Forwarding::SessionOfHandle: leaf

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
use super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
/// Parses the numeric session from an `fs-event-<session>` handle.
pub(in crate::Environment::Workspace::FileWatcherProvider) fn Fn(Handle:&str) -> Option<f64> {
	let Suffix = Handle.strip_prefix("fs-event-")?;

	if Suffix.is_empty() {
		return None;
	}

	let Session = Suffix.parse::<f64>().ok()?;

	if Session.is_finite() { Some(Session) } else { None }
}
