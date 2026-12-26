//! # LibraryMountain::Environment::Workspace::FileSystemProvider::WriteOperations::CopyDirectoryRecursive: fn

/// Recursively copies a directory tree from `source` into `target`.
/// Iterative (uses an explicit stack of `(SrcDir, DstDir)`) so it
/// cannot blow the Tokio task stack on very deep trees. Files inside
/// reuse `tokio::fs::copy`; directories are created with `create_dir`.
/// Symlinks are dereferenced.
///
/// # Errors
///
/// Returns `Err` when a directory or file operation fails or a file target
/// exists without `overwrite`.
pub(crate) async fn Fn(
	source:&PathBuf,

	Target:&PathBuf,

	overwrite:bool,
) -> Result<(), Error_Common::Enum> {

	// Pre-create the top-level target dir.
	if !fs::try_exists(Target).await.unwrap_or(false) {
		fs::create_dir(Target).await.map_err(|error| {
			Error_Common::Enum::FromStandardIOError(
				error,

				Target.clone(),

				"Copy.CreateTargetRoot",
			)
		})?;
	}

	let mut Stack:Vec<(PathBuf, PathBuf)> =
		vec![(source.clone(), Target.clone())];

	while let Some((SrcDir, DstDir)) = Stack.pop() {
		let mut Entries = fs::read_dir(&SrcDir).await.map_err(|error| {
			Error_Common::Enum::FromStandardIOError(
				error,

				SrcDir.clone(),

				"Copy.ReadDir",
			)
		})?;

		while let Some(Entry) = Entries.next_entry().await.map_err(|error| {
			Error_Common::Enum::FromStandardIOError(
				error,

				SrcDir.clone(),

				"Copy.NextEntry",
			)
		})? {
			let Name = Entry.file_name();

			let SrcPath = SrcDir.join(&Name);

			let DstPath = DstDir.join(&Name);

			let FileType = Entry.file_type().await.map_err(|error| {
				Error_Common::Enum::FromStandardIOError(
					error,

					SrcPath.clone(),

					"Copy.FileType",
				)
			})?;

			if FileType.is_dir() {
				if !fs::try_exists(&DstPath).await.unwrap_or(false) {
					fs::create_dir(&DstPath).await.map_err(|error| {
						Error_Common::Enum::FromStandardIOError(
							error,

							DstPath.clone(),

							"Copy.CreateSubDir",
						)
					})?;
				}

				Stack.push((SrcPath, DstPath));
			} else {
				if !overwrite && fs::try_exists(&DstPath).await.unwrap_or(false)

				{
					return Err(Error_Common::Enum::FileSystemFileExists(
						DstPath,
					));
				}

				fs::copy(&SrcPath, &DstPath).await.map_err(|error| {
					Error_Common::Enum::FromStandardIOError(
						error,

						SrcPath.clone(),

						"Copy.CopyFile",
					)
				})?;
			}
		}
	}

	Ok(())
}

use std::{
	path::PathBuf,
	sync::atomic::{AtomicU64, Ordering},
};

use Common::{Error::Common as Error_Common, FileSystem::DTO::Type};

use serde_json::Value;

use tokio::fs;

use super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};

use crate::dev_log;
