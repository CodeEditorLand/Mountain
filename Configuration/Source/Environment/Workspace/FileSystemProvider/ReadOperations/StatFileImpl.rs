//! # LibraryMountain::Environment::Workspace::FileSystemProvider::ReadOperations::StatFileImpl: fn

use std::path::PathBuf;
use Common::{
	Error::Common as Error_Common,
	FileSystem::DTO::{Stat, Type},
};
use tokio::fs;
use super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};

/// Returns metadata for `path` with symlink detection and ms timestamps.
///
/// # Errors
///
/// Returns `Err` when path security rejects `path` or IO fails.
pub(in crate::Environment::Workspace::FileSystemProvider) async fn Fn(
	env:&MountainEnvironment,

	path:&PathBuf,
) -> Result<Stat::Struct, Error_Common::Enum> {
	Utility::PathSecurity::Fn::Fn(&env.ApplicationState, path)?;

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
