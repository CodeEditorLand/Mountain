//! # LibraryMountain::Environment::Workspace::FileSystemProvider::ReadOperations::ReadDirectoryImpl: fn

use std::path::PathBuf;
use Common::{
	Error::Common as Error_Common,
	FileSystem::DTO::{Stat, Type},
};
use tokio::fs;
use super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};

/// Lists entries in directory `path`.
///
/// # Errors
///
/// Returns `Err` when path security rejects `path`, the path is not a
/// directory, or IO fails.
pub(in crate::Environment::Workspace::FileSystemProvider) async fn Fn(
	env:&MountainEnvironment,

	path:&PathBuf,
) -> Result<Vec<(String, Type::Enum)>, Error_Common::Enum> {
	Utility::PathSecurity::Fn::Fn(&env.ApplicationState, path)?;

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
