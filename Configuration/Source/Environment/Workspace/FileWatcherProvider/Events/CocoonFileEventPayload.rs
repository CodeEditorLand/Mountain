//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::Events::CocoonFileEventPayload: leaf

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

use super::super::State::Forwarding::SessionOfHandle::Fn as SessionOfHandle;
use super::FileUriOf::Fn as FileUriOf;
/// Builds the vanilla `FileSystemEvents` payload Mountain sends to Cocoon.
///
/// The per-kind URI arrays are the narrow exit consumed by
/// `ExtHostFileSystemEventService.$onFileEvent`; `handle`, `kind` and `path`
/// stay in the payload as the legacy-compatible alias fields and `session` is
/// included only for `fs-event-<session>` watchers.
pub(in crate::Environment::Workspace::FileWatcherProvider) fn Fn(
	Handle:&str,

	Kind:&Common::FileSystem::Watcher::EventKind::Enum,

	Path:&std::path::Path,

	IncludeSession:bool,
) -> serde_json::Value {
	let Uri = FileUriOf(Path);

	let (Created, Changed, Deleted) = match Kind {
		Common::FileSystem::Watcher::EventKind::Enum::Create => {
			(vec![Uri], Vec::new(), Vec::new())
		},

		Common::FileSystem::Watcher::EventKind::Enum::Change => {
			(Vec::new(), vec![Uri], Vec::new())
		},

		Common::FileSystem::Watcher::EventKind::Enum::Delete => {
			(Vec::new(), Vec::new(), vec![Uri])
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
