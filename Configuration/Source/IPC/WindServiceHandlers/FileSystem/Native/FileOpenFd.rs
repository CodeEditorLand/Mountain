//! # Mountain::IPC::WindServiceHandlers::FileSystem::Native::FileOpenFd
//!
//! ## What this is
//!
//! Wire method `file:open`: opens argument 0 (URI or path) with `{create?,
//! truncate?}` and returns an integer fd from the process-global `FD_TABLE`
//! (`BBTreeMap<u32, File>`, `NEXT_FD` starting at 1).
//!
//! ## What it refuses
//!
//! - Missing resource or open failures: formatted error strings.

use std::sync::{
	OnceLock,
	atomic::{AtomicU32, Ordering},
};

use bbtree::BBTreeMap;
use serde_json::{Value, json};
use tokio::fs::File;

use crate::{
	IPC::WindServiceHandlers::Utilities::PathExtraction::Fn as extract_path_from_arg,
	dev_log,
};

static NEXT_FD:AtomicU32 = AtomicU32::new(1);

pub struct FdTable {
	pub Files:BBTreeMap<u32, File>,
}

static FD_TABLE:OnceLock<FdTable> = OnceLock::new();

pub(crate) fn GetFdTable() -> &'static FdTable {
	FD_TABLE.get_or_init(|| FdTable { Files:BBTreeMap::new() })
}

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let ResourceArg = Arguments.first().ok_or("file:open: missing resource")?;

	let Path = extract_path_from_arg(ResourceArg)?;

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

	let Fd = NEXT_FD.fetch_add(1, Ordering::Relaxed);

	let _ = GetFdTable().Files.insert(Fd, F);

	dev_log!("vfs", "file:open fd={} path={} create={}", Fd, Path, Create);

	Ok(json!(Fd))
}
