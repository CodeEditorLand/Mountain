//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileOpenFd::Dispatch::Fn: open a file descriptor

/// Opens a resource and returns its allocated descriptor number.
///
/// # Errors
///
/// Returns `Err(String)` when the resource argument is missing or the open
/// fails.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let Path = extract_path_from_arg(
		Arguments.first().ok_or("file:open: missing resource")?,
	)?;

	let Create = M!(Arguments
		|> Key(1)
		|> Child("create")
		|> Flagged
		|> Default);

	let Truncate = M!(Arguments
		|> Key(1)
		|> Child("truncate")
		|> Flagged
		|> Default);

	let Append = M!(Arguments
		|> Key(1)
		|> Child("append")
		|> Flagged
		|> Default);

	let Truncate = super::ShouldTruncate::Fn(Create, Append, Truncate);

	let F = if Create {
		let mut OpenOpts = tokio::fs::OpenOptions::new();

		OpenOpts.write(true).create(true);

		if Truncate {
			OpenOpts.truncate(true);
		}

		OpenOpts
			.open(&Path)
			.await
			.map_err(|E| format!("file:open create '{}': {}", Path, E))?
	} else {
		tokio::fs::File::open(&Path)
			.await
			.map_err(|E| format!("file:open '{}': {}", Path, E))?
	};

	let Fd = super::super::State::NextFD::Static.fetch_add(1, Ordering::Relaxed)

		as u64;

	let _ = super::super::Query::GetFdTable::Fn().Files.insert(Fd, F);

	dev_log!(
		"vfs",

		"file:open fd={} path={} create={} append={} truncate={}",

		Fd,

		Path,

		Create,

		Append,

		Truncate
	);

	Ok(json!(Fd))
}

use std::sync::atomic::Ordering;

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn as extract_path_from_arg,
	dev_log,
};
