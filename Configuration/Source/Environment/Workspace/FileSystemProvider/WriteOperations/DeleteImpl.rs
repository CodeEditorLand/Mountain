//! # LibraryMountain::Environment::Workspace::FileSystemProvider::WriteOperations::DeleteImpl: fn

use std::{
	path::PathBuf,
	sync::atomic::{AtomicU64, Ordering},
};
use Common::{Error::Common as Error_Common, FileSystem::DTO::Type};
use serde_json::Value;
use tokio::fs;
use super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;

/// Deletes a file or directory at `path`, recursively when `recursive`.
///
/// `use_trash` moves the path to the OS trash first and falls back to direct
/// deletion when the host trash command is unavailable. A missing path returns
/// `Ok(())`.
///
/// # Errors
///
/// Returns `Err` when path security rejects `path` or deletion fails.
pub(in crate::Environment::Workspace::FileSystemProvider) async fn Fn(
	env:&MountainEnvironment,

	path:&PathBuf,

	recursive:bool,

	use_trash:bool,
) -> Result<(), Error_Common::Enum> {
	Utility::PathSecurity::Fn::Fn(&env.ApplicationState, path)?;

	if use_trash {
		match crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::MoveItemToTrash::Fn(
			vec![serde_json::json!(path.to_string_lossy())],
		)
		.await
		{
			Ok(Value) if Value.as_bool() == Some(true) => {
				return Ok(());
			},

			Other => {
				dev_log!(
					"file",
					"warn: [FileSystemProvider] trash for {} unavailable ({:?}); \
					 deleting directly",
					path.display(),
					Other
				);
			},
		}
	}

	match fs::metadata(path).await {
		Ok(metadata) => {
			(if metadata.is_dir() {
				if recursive {
					fs::remove_dir_all(path).await
				} else {
					fs::remove_dir(path).await
				}
			} else {
				fs::remove_file(path).await
			})
			.map_err(|error| {
				Error_Common::Enum::FromStandardIOError(
					error,
					path.clone(),
					"Delete",
				)
			})
		},

		// Idempotent success
		Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),

		Err(error) => {
			Err(Error_Common::Enum::FromStandardIOError(
				error,
				path.clone(),
				"Delete.Stat",
			))
		},
	}
}
