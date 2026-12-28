//! # LibraryMountain::Environment::Workspace::FileSystemProvider::ReadOperations::ReadFileImpl: fn

/// Reads a regular file at `path` through the typed local file-operation port.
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

	let Port = Async::Adapter::New(Local::Struct::New());

	let Metadata = Port
		.Stat(path)
		.await
		.map_err(|Error| Error_Common::Enum::from(Error))?;

	// Validate that the path exists and is a file, not a directory

	if Metadata.Is_Directory() {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"Path".to_string(),
			Reason:format!("Cannot read directory as file: {}", path.display()),
		});
	}

	Port.Read(path).await.map_err(|Error| Error_Common::Enum::from(Error))
}

use std::path::PathBuf;

use Common::Error::Common as Error_Common;

use Hosted::File::Port::{Async, Async::Trait as _, Local};

use super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
