//! # LibraryMountain::Environment::Workspace::FileSystemProvider::ReadOperations::ReadFileImpl: reads a regular file at `path` through the typed local file-operation port

/// Reads a regular file at `path` through the typed local file-operation port.
///
/// # Errors
///
/// Returns `Err` when path security rejects `path`, the path is a directory,
/// or IO fails.
pub(crate) async fn Fn(
	env: &MountainEnvironment,

	path: &PathBuf,
) -> Result<Vec<u8>, Error_Common::ErrorCommon> {
	Utility::PathSecurity::Fn::Fn(&env.ApplicationState, path)?;

	let Port = Async::Adapter::New(Local::PortLocal::New());

	// Validate that the path exists and is a file, not a directory

	if Port
		.Stat(path)
		.await
		.map_err(|Error| Error_Common::ErrorCommon::from(Error))?
		.Is_Directory()
	{
		return Err(Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "Path".to_string(),
			Reason: format!(
				"Cannot read directory as file: {}",
				path.display()
			),
		});
	}

	Port.Read(path)
		.await
		.map_err(|Error| Error_Common::ErrorCommon::from(Error))
}

use std::path::PathBuf;

use Common::Error::Common as Error_Common;
use Hosted::File::Port::{Async, Async::PortAsync as _, Local};

use super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
