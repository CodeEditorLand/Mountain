//! # LibraryMountain::Environment::Workspace::FileSystemProvider::WriteOperations::CreateDirectoryImpl: fn

use std::{
	path::PathBuf,
	sync::atomic::{AtomicU64, Ordering},
};
use Common::{Error::Common as Error_Common, FileSystem::DTO::Type};
use serde_json::Value;
use tokio::fs;
use super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;

/// Creates a directory at `path`, recursively when `recursive`.
///
/// # Errors
///
/// Returns `Err` when path security rejects `path`, the parent is a file, or
/// directory creation fails.
pub(in crate::Environment::Workspace::FileSystemProvider) async fn Fn(
	env:&MountainEnvironment,

	path:&PathBuf,

	recursive:bool,
) -> Result<(), Error_Common::Enum> {
	Utility::PathSecurity::Fn::Fn(&env.ApplicationState, path)?;

	// Validate that parent path doesn't point to a file
	match path.parent().filter(|p| !p.as_os_str().is_empty()) {
		Some(parent_path) => {
			if fs::try_exists(parent_path).await.unwrap_or(false) {
				if fs::metadata(parent_path)
					.await
					.map_err(|error| {
						Error_Common::Enum::FromStandardIOError(
							error,
							parent_path.to_path_buf(),
							"CreateDirectory.ParentStat",
						)
					})?
					.is_file()
				{
					return Err(Error_Common::Enum::InvalidArgument {
						ArgumentName:"Path".to_string(),
						Reason:format!(
							"Cannot create directory: parent path is a file: \
							 {}",
							parent_path.display()
						),
					});
				}
			}
		},

		None => {},
	}

	(if recursive {
		fs::create_dir_all(path).await
	} else {
		fs::create_dir(path).await
	})
	.map_err(|error| {
		Error_Common::Enum::FromStandardIOError(
			error,
			path.clone(),
			"CreateDirectory",
		)
	})
}
