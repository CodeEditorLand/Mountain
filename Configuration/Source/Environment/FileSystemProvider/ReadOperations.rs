//! # LibraryMountain::Environment::FileSystemProvider::ReadOperations: read ops
//!
//! ## Contract
//!
//! - `ReadFileImpl(<Environment>, <Path>) -> Result<Vec<u8>,
//!   Error_Common::Enum>`: reads a regular file after path security.
//! - `StatFileImpl(<Environment>, <Path>) -> Result<Stat::Struct,
//!   Error_Common::Enum>`: returns the type bitmask (including symlink via
//!   `symlink_metadata`), ms timestamps and size.
//! - `ReadDirectoryImpl(<Environment>, <Path>) -> Result<Vec<(String,
//!   Type::Enum)>, Error_Common::Enum>`: lists entries classified
//!   `File`/`Directory`/`SymbolicLink`/`Unknown`.
//! - `MUST` run `Utility::PathSecurity::Fn` before any disk access.
//! - Refuses disallowed paths (mechanism: `Result` from path security), reading
//!   a directory or listing a non-directory (mechanism: `Result` returning
//!   `InvalidArgument`), and IO errors (mechanism: `FromStandardIOError`).
//!
//! ## Limits
//!
//! - `StatFileImpl` sets `Permissions` to `None` and reports timestamp `0` when
//!   the platform cannot supply it.
//! - Directory entries whose type cannot be read are classified `Unknown`.
//! - These functions only serve local disk paths: a non-`file` URI scheme is
//!   intercepted by the `Reader` trait impl in the parent module and forwarded
//!   to the extension-host provider instead of reaching `ReadFileImpl`,
//!   `StatFileImpl` or `ReadDirectoryImpl`.
//!
//! Cohesive mechanism: ReadFileImpl, StatFileImpl and ReadDirectoryImpl share
//! path security and the read-operation surface.

use std::path::PathBuf;

use Common::{
	Error::Common as Error_Common,
	FileSystem::DTO::{Stat, Type},
};
use tokio::fs;

use super::super::{MountainEnvironment::MountainEnvironment, Utility};

/// Reads a regular file at `path`.
///
/// # Errors
///
/// Returns `Err` when path security rejects `path`, the path is a directory,
/// or IO fails.
pub(super) async fn ReadFileImpl(
	env:&MountainEnvironment,

	path:&PathBuf,
) -> Result<Vec<u8>, Error_Common::Enum> {
	Utility::PathSecurity::Fn(&env.ApplicationState, path)?;

	// Validate that the path exists and is a file, not a directory

	if fs::metadata(path)
		.await
		.map_err(|error| {
			Error_Common::Enum::FromStandardIOError(
				error,
				path.clone(),
				"ReadFile.Stat",
			)
		})?
		.is_dir()
	{
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"Path".to_string(),
			Reason:format!("Cannot read directory as file: {}", path.display()),
		});
	}

	fs::read(path).await.map_err(|error| {
		Error_Common::Enum::FromStandardIOError(error, path.clone(), "ReadFile")
	})
}

/// Returns metadata for `path` with symlink detection and ms timestamps.
///
/// # Errors
///
/// Returns `Err` when path security rejects `path` or IO fails.
pub(super) async fn StatFileImpl(
	env:&MountainEnvironment,

	path:&PathBuf,
) -> Result<Stat::Struct, Error_Common::Enum> {
	Utility::PathSecurity::Fn(&env.ApplicationState, path)?;

	let metadata = fs::metadata(path).await.map_err(|error| {
		Error_Common::Enum::FromStandardIOError(error, path.clone(), "StatFile")
	})?;

	let mut file_type = 0_u8;

	if metadata.is_file() {
		file_type |= Type::Enum::File as u8;
	}

	if metadata.is_dir() {
		file_type |= Type::Enum::Directory as u8;
	}

	// Check for symbolic link separately using symlink_metadata()

	if fs::symlink_metadata(path)
		.await
		.map_err(|error| {
			Error_Common::Enum::FromStandardIOError(
				error,
				path.clone(),
				"StatFile.FileType",
			)
		})?
		.is_symlink()
	{
		file_type |= Type::Enum::SymbolicLink as u8;
	}

	// Note: Windows typically doesn't support creation_time, handle gracefully
	let get_milli_timestamp =
		|system_time_result:Result<std::time::SystemTime, _>| -> u64 {
			system_time_result
				.ok()
				.and_then(|time| {
					time.duration_since(std::time::SystemTime::UNIX_EPOCH).ok()
				})
				.map_or(0, |duration| duration.as_millis() as u64)
		};

	Ok(Stat::Struct {
		CreationTime:get_milli_timestamp(metadata.created()),

		FileType:file_type,

		ModificationTime:get_milli_timestamp(metadata.modified()),

		// Permissions are not captured yet: Unix mode bits and Windows
		// attributes are not extracted, so this defaults to inherited
		// permissions.
		Permissions:None,

		Size:metadata.len(),
	})
}

/// Lists entries in directory `path`.
///
/// # Errors
///
/// Returns `Err` when path security rejects `path`, the path is not a
/// directory, or IO fails.
pub(super) async fn ReadDirectoryImpl(
	env:&MountainEnvironment,

	path:&PathBuf,
) -> Result<Vec<(String, Type::Enum)>, Error_Common::Enum> {
	Utility::PathSecurity::Fn(&env.ApplicationState, path)?;

	// Validate that the path exists and is a directory
	let metadata = fs::metadata(path).await.map_err(|error| {
		Error_Common::Enum::FromStandardIOError(
			error,
			path.clone(),
			"ReadDirectory.Stat",
		)
	})?;

	M!(Guard(
		metadata.is_dir(),
		Error_Common::Enum::InvalidArgument {
			ArgumentName:"Path".to_string(),
			Reason:format!(
				"Cannot read directory: path is not a directory: {}",
				path.display()
			),
		}
	));

	let mut entries = Vec::new();

	let mut read_dir = fs::read_dir(path).await.map_err(|error| {
		Error_Common::Enum::FromStandardIOError(
			error,
			path.clone(),
			"ReadDirectory",
		)
	})?;

	while let Some(entry_result) =
		read_dir.next_entry().await.map_err(|error| {
			Error_Common::Enum::FromStandardIOError(
				error,
				path.clone(),
				"ReadDirectory.NextEntry",
			)
		})? {
		// Determine file type including symbolic link detection

		entries.push((
			entry_result.file_name().to_string_lossy().into_owned(),
			match entry_result.file_type().await {
				Ok(ft) => {
					if ft.is_symlink() {
						Type::Enum::SymbolicLink
					} else if ft.is_dir() {
						Type::Enum::Directory
					} else if ft.is_file() {
						Type::Enum::File
					} else {
						Type::Enum::Unknown
					}
				},

				Err(_) => Type::Enum::Unknown,
			},
		));
	}

	// `read_dir` yields filesystem order; sort by name so callers receive a
	// deterministic listing.
	entries.sort_by(|A, B| A.0.cmp(&B.0));

	Ok(entries)
}
