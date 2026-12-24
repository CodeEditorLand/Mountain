//! # LibraryMountain::Environment::Workspace::FileSystemProvider::WriteOperations::CopyImpl: fn

use std::{
	path::PathBuf,
	sync::atomic::{AtomicU64, Ordering},
};
use Common::{Error::Common as Error_Common, FileSystem::DTO::Type};
use serde_json::Value;
use tokio::fs;
use super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;
use super::CopyDirectoryRecursive;

/// Copies `source` to `Target`, recursively for directories.
///
/// # Errors
///
/// Returns `Err` when path security rejects either path, the source is
/// missing, copying to itself, the target exists without `overwrite`, or IO
/// fails.
pub(in crate::Environment::Workspace::FileSystemProvider) async fn Fn(
	env:&MountainEnvironment,

	source:&PathBuf,

	Target:&PathBuf,

	overwrite:bool,
) -> Result<(), Error_Common::Enum> {
	Utility::PathSecurity::Fn::Fn(&env.ApplicationState, source)?;

	Utility::PathSecurity::Fn::Fn(&env.ApplicationState, Target)?;

	// Validate that source exists
	M!(Guard(
		fs::try_exists(source).await.unwrap_or(false),
		Error_Common::Enum::FileSystemNotFound(source.clone())
	));

	// Call StatFileImpl from the ReadOperations module
	let source_metadata =
		super::ReadOperations::StatFileImpl::Fn(env, source).await?;

	let SourceIsDir =
		(source_metadata.FileType & Type::Enum::Directory as u8) != 0;

	// Prevent copying file/dir to itself (which would truncate or
	// recursively explode).
	if fs::canonicalize(source).await.ok().as_ref()
		== fs::canonicalize(Target).await.ok().as_ref()
	{
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"Target".to_string(),
			Reason:"Cannot copy file to itself".to_string(),
		});
	}

	M!(Guard(
		overwrite || !fs::try_exists(Target).await.unwrap_or(false),
		Error_Common::Enum::FileSystemFileExists(Target.clone())
	));

	// Create target parent directory if needed (works for both file
	// and directory copies; the directory copy below also creates
	// the target itself).
	match Target.parent() {
		Some(target_parent) => {
			if !fs::try_exists(target_parent).await.unwrap_or(false) {
				fs::create_dir_all(target_parent).await.map_err(|error| {
					Error_Common::Enum::FromStandardIOError(
						error,
						target_parent.to_path_buf(),
						"Copy.CreateTargetParent",
					)
				})?;
			}
		},

		None => {},
	}

	if SourceIsDir {
		// Recursive directory copy. Walks the source tree iteratively
		// (avoids deep async recursion blowing the stack on
		// pathological depths) and re-creates each entry under the
		// target. Symlinks are followed to match VS Code's
		// `IFileService.copy`.
		return CopyDirectoryRecursive::Fn(source, Target, overwrite).await;
	}

	fs::copy(source, Target).await.map(|_| ()).map_err(|error| {
		Error_Common::Enum::FromStandardIOError(error, source.clone(), "Copy")
	})
}
