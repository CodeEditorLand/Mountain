//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::Events::CocoonFileEventPayload: builds the vanilla `FileSystemEvents` payload Mountain sends to Cocoon

/// Builds the vanilla `FileSystemEvents` payload Mountain sends to Cocoon.
///
/// The per-kind URI arrays are the narrow exit consumed by
/// `ExtHostFileSystemEventService.$onFileEvent`; `handle`, `kind` and `path`
/// stay in the payload as the legacy-compatible alias fields and `session` is
/// included only for `fs-event-<session>` watchers.
pub(crate) fn Fn(
	Handle: &str,

	Kind: &Common::FileSystem::Watcher::EventKind::WatcherEventKindEnum,

	Path: &std::path::Path,

	IncludeSession: bool,
) -> serde_json::Value {
	let URI = FileURIOf(Path);

	let (Created, Changed, Deleted) = match Kind {
		Common::FileSystem::Watcher::EventKind::WatcherEventKindEnum::Create => {
			(vec![URI], Vec::new(), Vec::new())
		},

		Common::FileSystem::Watcher::EventKind::WatcherEventKindEnum::Change => {
			(Vec::new(), vec![URI], Vec::new())
		},

		Common::FileSystem::Watcher::EventKind::WatcherEventKindEnum::Delete => {
			(Vec::new(), Vec::new(), vec![URI])
		},
	};

	let mut Payload = json!({
		"changed": Changed,
		"created": Created,
		"deleted": Deleted,
		"handle": Handle,
		"kind": Kind.AsString(),
		"path": Path.to_string_lossy().to_string(),
	});

	if IncludeSession {
		if let Some(Session) = SessionOfHandle(Handle) {
			Payload["session"] = json!(Session);
		}
	}

	Payload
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

use super::{
	super::{
		super::super::MountainEnvironment::MountainEnvironment,
		State::Forwarding::SessionOfHandle::Fn as SessionOfHandle,
	},
	FileURIOf::Fn as FileURIOf,
};
use crate::dev_log;
