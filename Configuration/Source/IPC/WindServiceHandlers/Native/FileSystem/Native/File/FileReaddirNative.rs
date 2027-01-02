//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileReaddirNative: lists a directory as `[name, fileType]` pairs
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: lists `Arguments[0]` through the
//!   typed local file-operation port and returns `[[name, fileType]]` pairs.
//! - `MUST` encode `FileType` as `File=1`, `Directory=2`, `SymbolicLink=64`,
//!   checking symlink before directory (mechanism: `Entry_Kind` match).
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
pub async fn Fn(Arguments: Vec<Value>) -> Result<Value, String> {
	let Path = extract_path_from_arg(
		Arguments.get(0).ok_or("Missing directory path")?,
	)?;

	// Emit at the default-visible `vfs` level instead of
	// `vfs-verbose`: readdir fires at most once per folder expand
	// (unlike stat which fires per probe), and it is the primary
	// observable for "is the Explorer view calling through to
	// Mountain?" diagnostics. The handler itself stays cheap.
	dev_log!("vfs", "readdir: {}", Path);

	let Port = Async::Adapter::New(Local::PortLocal::New());

	let Entries =
		Port.Read_Directory(std::path::Path::new(&Path)).await.map_err(
			|Error| {
				match Error {
				Error @ Hosted::File::Port::Error::PortErrorEnum::Not_Found(_) => {
					format!("readdir: {} resource not found ({})", Path, Error)
				},

				Error => format!("Failed to readdir: {} ({})", Path, Error),
			}
			},
		)?;

	let mut Result: Vec<(String, u64)> = Entries
		.into_iter()
		.map(|Each| {
			let FileType = match Each.Kind {
				Entry_Kind::PortEntry_Kind::Symbolic_Link => 64,

				Entry_Kind::PortEntry_Kind::Directory => 2,

				Entry_Kind::PortEntry_Kind::File
				| Entry_Kind::PortEntry_Kind::Unknown => 1,
			};

			(Each.Name, FileType)
		})
		.collect();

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
use Hosted::File::Port::{Async, Async::PortAsync as _, Entry_Kind, Local};

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn as extract_path_from_arg,
	dev_log,
};
