//! # LibraryMountain::IPC::WindServiceHandlers::FileSystem::Native::FileWatch
//!
//! ## Contract
//!
//! - `Fn(RunTime, Arguments) -> Result<Value, String>`: registers a watcher for
//!   `Arguments[0]` with `Arguments[1].recursive` (default `false`) and
//!   `Arguments[1].excludes` (string globs joined by `|`), returning the
//!   numeric handle as a JSON string.
//! - `MUST` also accept VS Code's `DiskFileSystemProviderClient` shape
//!   `[sessionId, requestId, resource, options]`: when four arguments are
//!   present with string `sessionId` and `requestId`, the watcher uses
//!   `resource`/`options` (a string or URI object) and returns the
//!   session-scoped handle `<sessionId>:<requestId>` so `sky://vfs/fileChange`
//!   payloads can be filtered per renderer session.
//! - `MUST` allocate non-session handles monotonically from 1 (mechanism:
//!   `WatchHandleSequence` `AtomicU64`).
//! - Refuses a missing resource (`"file:watch: missing resource"`) and
//!   registration failures as `"file:watch: <error>"` (mechanism:
//!   `ok_or`/`map_err`).
//!
//! ## Limits
//!
//! - An empty or non-array `excludes` becomes `None`.
//! - Handle uniqueness is per process only; the environment owns watcher
//!   lifetime. The session-scoped handle shape relies on `requestId` being
//!   unique per session (VS Code generates a UUID per watch request).
//!
//! Implementation detail: `WatchHandleSequence` is used only by `Fn`.

use std::{
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
};

use Common::FileSystem::{Watcher, Watcher::Trait as _};
use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Utilities::PathExtraction::Fn as extract_path_from_arg,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Monotonic watcher handle counter; starts at 1.
static WatchHandleSequence:AtomicU64 = AtomicU64::new(1);

/// Registers a filesystem watcher and returns its handle.
///
/// # Errors
///
/// Returns `Err(String)` when the resource argument is missing or the
/// environment refuses the registration.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	// VS Code's `DiskFileSystemProviderClient.watch` sends
	// `[sessionId, requestId, resource, options]`; Mountain-native callers
	// (Wind's provider, Rest's adapted bridge) send `[resource, options]`.
	let HasSessionShape = Arguments.len() >= 4
		&& Arguments.get(0).is_some_and(Value::is_string)
		&& Arguments
			.get(1)
			.is_some_and(|Each| Each.is_string() || Each.is_number());

	let (SessionId, ResourceArgument, OptionsArgument) = if HasSessionShape {
		(
			Arguments.get(0).and_then(Value::as_str).map(str::to_string),
			Arguments.get(2),
			Arguments.get(3),
		)
	} else {
		(None, Arguments.get(0), Arguments.get(1))
	};

	let Path = extract_path_from_arg(
		ResourceArgument.ok_or("file:watch: missing resource")?,
	)?;

	let Options = OptionsArgument.cloned().unwrap_or(Value::Null);

	let IsRecursive = M!(Options
		|> Key("recursive")
		|> Flagged
		|> Default);

	let Pattern:Option<String> = M!(Options
		|> Key("excludes")
		|> Listed
		|> Map(|Arr| {
			let Globs:Vec<&str> =
				Arr.iter().filter_map(Value::as_str).collect();

			if Globs.is_empty() { None } else { Some(Globs.join("|")) }
		})
		|> Default);

	let Handle = match SessionId {
		Some(Session) => {
			let RequestId = Arguments
				.get(1)
				.and_then(|Each| {
					Each.as_str()
						.map(str::to_string)
						.or_else(|| Each.as_u64().map(|N| N.to_string()))
				})
				.unwrap_or_else(|| {
					WatchHandleSequence
						.fetch_add(1, Ordering::Relaxed)
						.to_string()
				});

			format!("{}:{}", Session, RequestId)
		},

		None => WatchHandleSequence.fetch_add(1, Ordering::Relaxed).to_string(),
	};

	dev_log!(
		"filewatcher",
		"file:watch handle={} path={} recursive={} pattern={:?}",
		Handle,
		Path,
		IsRecursive,
		Pattern
	);

	RunTime
		.Environment
		.RegisterWatcher(
			Handle.clone(),
			PathBuf::from(&Path),
			IsRecursive,
			Pattern,
		)
		.await
		.map_err(|E| format!("file:watch: {E}"))?;

	Ok(json!(Handle))
}
