//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileReaddirNative
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: reads `Arguments[0]` and returns
//!   `[[name, fileType]]` pairs.
//! - `MUST` encode `FileType` as `File=1`, `Directory=2`, `SymbolicLink=64`,
//!   checking symlink before directory (mechanism: `is_symlink`/`is_dir`).
//! - Refuses a missing path (`"Missing directory path"`) and read failures:
//!   not-found as `"readdir: <path> resource not found (<error>)"`, others as
//!   `"Failed to readdir: <path> (<error>)"` (mechanism: `ok_or`/`map_err`).
//!
//! ## Limits
//!
//! - Does not follow symlinks; a symlink to a directory is reported as `64`.
//! - Per-entry errors propagate as plain `io::Error` strings.

/// Lists a directory as `[name, fileType]` pairs.
///
/// # Errors
///
/// Returns `Err(String)` when the path argument is missing, the directory
/// cannot be opened, or an entry cannot be read.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let Path = extract_path_from_arg(
		Arguments.get(0).ok_or("Missing directory path")?,
	)?;

	// Emit at the default-visible `vfs` level instead of
	// `vfs-verbose`: readdir fires at most once per folder expand
	// (unlike stat which fires per probe), and it is the primary
	// observable for "is the Explorer view calling through to
	// Mountain?" diagnostics. The handler itself stays cheap.
	dev_log!("vfs", "readdir: {}", Path);

	let mut Entries = tokio::fs::read_dir(&Path).await.map_err(|E| {
		if E.kind() == std::io::ErrorKind::NotFound {
			format!("readdir: {} resource not found ({})", Path, E)
		} else {
			format!("Failed to readdir: {} ({})", Path, E)
		}
	})?;

	let mut Result:Vec<(String, u64)> = Vec::new();

	while let Some(Entry) =
		Entries.next_entry().await.map_err(|E| E.to_string())?
	{
		let Name = M!(Entry.file_name() |> Lossy);

		let FileType = Entry.file_type().await.map_err(|E| E.to_string())?;

		Result.push((
			Name,

			(if FileType.is_symlink() {
				64
			} else if FileType.is_dir() {
				2
			} else {
				1
			}),
		));
	}

	// `read_dir` yields filesystem order; sort by name so the reply is
	// deterministic across filesystems.
	Result.sort_by(|A, B| A.0.cmp(&B.0));

	Ok(json!(
		Result
			.into_iter()
			.map(|(Name, FileType)| json!([Name, FileType]))
			.collect::<Vec<_>>()
	))
}

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn as extract_path_from_arg,
	dev_log,
};
