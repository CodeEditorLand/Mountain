//! # Mountain::IPC::WindServiceHandlers::FileSystem::Native::FileOpenFd
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: opens `Arguments[0]` and returns
//!   a numeric fd from the process-global `FDTable`.
//! - `MUST` allocate monotonically increasing fds starting at 1 (mechanism:
//!   `NextFD` `AtomicU32`).
//! - `MUST` open with `write` + `create` when `Arguments[1].create` is true,
//!   honouring `truncate` only in that branch (mechanism: `OpenOptions`).
//! - Refuses a missing resource or open failures with formatted `Err(String)`
//!   (mechanism: `ok_or`/`map_err`).
//!
//! ## Limits
//!
//! - `create: false` opens read-only and ignores `truncate`.
//! - Fds are never reused and the table is not capped or reaped except by
//!   `file:close`.
//!
//! Cohesive mechanism: `FdTable`, `FDTable`, `NextFD`, `GetFdTable` and `Fn`
//! share the process-global descriptor table; splitting them would break the
//! fd contract used by `FileCloseFd`, `FileReadFd` and `FileWriteFd`.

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

/// Monotonic counter for descriptor numbers; starts at 1.
static NextFD:AtomicU32 = AtomicU32::new(1);

/// Open descriptors keyed by numeric fd.
pub struct FdTable {
	/// Open files keyed by their allocated numeric fd.
	pub Files:BBTreeMap<u64, File>,
}

/// Lazily initialised process-global descriptor table.
static FDTable:OnceLock<FdTable> = OnceLock::new();

/// Returns the process-global descriptor table, initialising it on first use.
pub(crate) fn GetFdTable() -> &'static FdTable {
	FDTable.get_or_init(|| FdTable { Files:BBTreeMap::new() })
}

/// Opens a resource and returns its allocated descriptor number.
///
/// # Errors
///
/// Returns `Err(String)` when the resource argument is missing or the open
/// fails.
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

	let Fd = NextFD.fetch_add(1, Ordering::Relaxed) as u64;

	let _ = GetFdTable().Files.insert(Fd, F);

	dev_log!("vfs", "file:open fd={} path={} create={}", Fd, Path, Create);

	Ok(json!(Fd))
}
