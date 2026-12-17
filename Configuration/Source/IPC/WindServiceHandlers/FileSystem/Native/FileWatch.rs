//! # Mountain::IPC::WindServiceHandlers::FileSystem::Native::FileWatch
//!
//! ## What this is
//!
//! Wire method `file:watch`: registers a native watcher for argument 0 (URI or
//! path) with `{recursive, excludes}` from argument 1 (excludes joined by `|`),
//! returning the numeric token string that `file:unwatch` later passes back;
//! `WatchHandleSequence` lives here because `Fn` alone reads it.
//!
//! ## What it refuses
//!
//! - Missing resource or registration failures: formatted error strings.

use std::{
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
};

use CommonLibrary::FileSystem::{Watcher, Watcher::Trait as _};
use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Utilities::PathExtraction::Fn as extract_path_from_arg,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

static WatchHandleSequence:AtomicU64 = AtomicU64::new(1);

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
