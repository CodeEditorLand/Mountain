//! # LibraryMountain::Environment::Workspace::FileSystemProvider::WriteOperations::WriteFileImpl: fn

use std::{
	path::PathBuf,
	sync::atomic::{AtomicU64, Ordering},
};
use Common::{Error::Common as Error_Common, FileSystem::DTO::Type};
use serde_json::Value;
use tokio::fs;
use super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;

/// Writes `content` to `path` with create/overwrite semantics.
///
/// # Errors
///
/// Returns `Err` when path security rejects `path`, `content` exceeds 1 GB,
/// the target exists without `overwrite`, the target is missing without
/// `create`, or IO fails.
pub(in crate::Environment::Workspace::FileSystemProvider) async fn Fn(
	env:&MountainEnvironment,

	path:&PathBuf,

	content:Vec<u8>,

	create:bool,

	overwrite:bool,
) -> Result<(), Error_Common::Enum> {
	Utility::PathSecurity::Fn::Fn(&env.ApplicationState, path)?;

	// Validate that Content is not excessively large to prevent memory issues
	if content.len() > 1024 * 1024 * 1024 {
		// 1 GB limit
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"Content".to_string(),
			Reason:"Content exceeds maximum size limit of 1GB".to_string(),
		});
	}

	let path_exists = fs::try_exists(path).await.unwrap_or(false);

	if path_exists && !overwrite {
		return Err(Error_Common::Enum::FileSystemFileExists(path.clone()));
	}

	M!(Guard(
		path_exists || create,
		Error_Common::Enum::FileSystemNotFound(path.clone())
	));

	// Create parent directories if they don't exist
	match path.parent() {
		Some(parent_directory) => {
			if !fs::try_exists(parent_directory).await.unwrap_or(false) {
				fs::create_dir_all(parent_directory).await.map_err(
					|error| {
						Error_Common::Enum::FromStandardIOError(
							error,
							parent_directory.to_path_buf(),
							"WriteFile.CreateParent",
						)
					},
				)?;
			}
		},

		None => {},
	}

	// Stage in a sibling temporary file and rename over the target so an
	// interrupted write leaves the previous file intact. The counter keeps
	// concurrent writes to the same path from sharing a staging file.
	static TempCounter:AtomicU64 = AtomicU64::new(0);

	let TempPath = match path.file_name() {
		Some(Name) => {
			let mut TempName = std::ffi::OsString::from(Name);

			TempName.push(format!(
				".tmp-{}-{}",
				std::process::id(),
				TempCounter.fetch_add(1, Ordering::Relaxed)
			));

			path.with_file_name(TempName)
		},

		// No file name (e.g. a filesystem root): fall back to a direct write.
		None => path.clone(),
	};

	if let Err(Error) = fs::write(&TempPath, &content).await {
		let _ = fs::remove_file(&TempPath).await;

		return Err(Error_Common::Enum::FromStandardIOError(
			Error,
			path.clone(),
			"WriteFile",
		));
	}

	if TempPath != *path {
		if let Err(Error) = fs::rename(&TempPath, path).await {
			let _ = fs::remove_file(&TempPath).await;

			return Err(Error_Common::Enum::FromStandardIOError(
				Error,
				path.clone(),
				"WriteFile.Rename",
			));
		}
	}

	Ok(())
}
