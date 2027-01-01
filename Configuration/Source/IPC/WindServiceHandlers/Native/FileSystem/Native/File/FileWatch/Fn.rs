//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileWatch::Fn::Fn: registers a filesystem watcher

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

	let (SessionID, ResourceArgument, OptionsArgument) = if HasSessionShape {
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

	let Handle = match SessionID {
		Some(Session) => {
			format!(
				"{}:{}",

				Session,

				Arguments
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
					})
			)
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

	M!((RunTime
		.Environment
		.RegisterWatcher(
			Handle.clone(),

			PathBuf::from(&Path),

			IsRecursive,

			Pattern,
		)
		.await) |> Context("file:watch"))?;

	Ok(json!(Handle))
}

use std::{
	path::PathBuf,
	sync::{Arc, atomic::Ordering},
};

use Common::FileSystem::{Watcher, Watcher::ContractWatcher as _};

use serde_json::{Value, json};

use super::WatchHandleSequence::Const as WatchHandleSequence;

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn as extract_path_from_arg,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
