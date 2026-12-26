//! # LibraryMountain::Environment::Workspace::FileSystemProvider::ReadOperations::ReadFileImpl: fn

/// Reads a regular file at `path`.
///
/// # Errors
///
/// Returns `Err` when path security rejects `path`, the path is a directory,
/// or IO fails.
pub(crate) async fn Fn(
	env:&MountainEnvironment,

	path:&PathBuf,
) -> Result<Vec<u8>, Error_Common::Enum> {

	Utility::PathSecurity::Fn::Fn(&env.ApplicationState, path)?;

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

use std::path::PathBuf;

use Common::{
	Error::Common as Error_Common,
	FileSystem::DTO::{Stat, Type},
};

use tokio::fs;

use super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
