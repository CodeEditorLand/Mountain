//! # Mountain::IPC::WindServiceHandlers::FileSystem::Native::FileWatch
//!
//! ## Contract
//!
//! - `Fn(RunTime, Arguments) -> Result<Value, String>`: registers a watcher for
//!   `Arguments[0]` with `Arguments[1].recursive` (default `false`) and
//!   `Arguments[1].excludes` (string globs joined by `|`), returning the
//!   numeric handle as a JSON string.
//! - `MUST` allocate handles monotonically from 1 (mechanism:
//!   `WatchHandleSequence` `AtomicU64`).
//! - Refuses a missing resource (`"file:watch: missing resource"`) and
//!   registration failures as `"file:watch: <error>"` (mechanism:
//!   `ok_or`/`map_err`).
//!
//! ## Limits
//!
//! - An empty or non-array `excludes` becomes `None`.
//! - Handle uniqueness is per process only; the environment owns watcher
//!   lifetime.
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
	let ResourceArg = Arguments.get(0).ok_or("file:watch: missing resource")?;

	let Path = extract_path_from_arg(ResourceArg)?;

	let IsRecursive = M!(Arguments
		|> Key(1)
		|> Child("recursive")
		|> Flagged
		|> Default);

	let Pattern:Option<String> = M!(Arguments
		|> Key(1)
		|> Child("excludes")
		|> Listed
		|> Map(|Arr| {
			let Globs:Vec<&str> =
				Arr.iter().filter_map(Value::as_str).collect();

			if Globs.is_empty() { None } else { Some(Globs.join("|")) }
		})
		|> Default);

	let Handle =
		WatchHandleSequence.fetch_add(1, Ordering::Relaxed).to_string();

	dev_log!(
		"filewatcher",
		"file:watch handle={} path={} recursive={} pattern={:?}",
		Handle,
		Path,
		IsRecursive,
		Pattern
	);

	let Root = PathBuf::from(&Path);

	RunTime
		.Environment
		.RegisterWatcher(Handle.clone(), Root, IsRecursive, Pattern)
		.await
		.map_err(|E| format!("file:watch: {E}"))?;

	Ok(json!(Handle))
}
