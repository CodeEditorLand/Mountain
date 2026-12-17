//! # Mountain::IPC::WindServiceHandlers::FileSystem::Native::FileCloseFd
//!
//! ## What this is
//!
//! Wire method `file:close`: closes the fd from `file:open` (argument 0) and
//! removes its table entry.
//!
//! ## What it refuses
//!
//! - Unknown or zero fds: silently ignored (VS Code may close an already-closed
//!   fd during teardown); always returns `null`.

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::FileSystem::Native::FileOpenFd::GetFdTable,
	dev_log,
};

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let Fd =
		(Arguments).get(0).and_then(::serde_json::Value::as_u64).unwrap_or(0)
			as u32;

	if Fd == 0 {
		return Ok(Value::Null);
	}

	let Removed = GetFdTable().Files.remove(&Fd).is_some();

	dev_log!("vfs", "file:close fd={} removed={}", Fd, Removed);

	Ok(Value::Null)
}
