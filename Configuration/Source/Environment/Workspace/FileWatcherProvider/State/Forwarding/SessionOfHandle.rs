//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::State::Forwarding::SessionOfHandle: parses the numeric session from an `fs-event-<session>` handle

/// Parses the numeric session from an `fs-event-<session>` handle.
pub(crate) fn Fn(Handle: &str) -> Option<f64> {
	let Suffix = Handle.strip_prefix("fs-event-")?;

	if Suffix.is_empty() {
		return None;
	}

	let Session = Suffix.parse::<f64>().ok()?;

	if Session.is_finite() { Some(Session) } else { None }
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

use super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
