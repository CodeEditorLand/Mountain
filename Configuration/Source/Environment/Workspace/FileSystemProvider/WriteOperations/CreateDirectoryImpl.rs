//! # LibraryMountain::Environment::Workspace::FileSystemProvider::WriteOperations::CreateDirectoryImpl: creates a directory at `path`, recursively when `recursive`, through the typed local file-operation port

/// Creates a directory at `path`, recursively when `recursive`, through the
/// typed local file-operation port.
///
/// # Errors
///
/// Returns `Err` when path security rejects `path`, the parent is a file, or
/// directory creation fails.
pub(crate) async fn Fn(
	env: &MountainEnvironment,

	path: &PathBuf,

	recursive: bool,
) -> Result<(), Error_Common::ErrorCommon> {
	Utility::PathSecurity::Fn::Fn(&env.ApplicationState, path)?;

	let Port = Async::Adapter::New(Local::PortLocal::New());

	// Validate that parent path doesn't point to a file
	match path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
		Some(parent_path) => {
			if Port.Exists(parent_path).await.unwrap_or(false) {
				if Port
					.Stat(parent_path)
					.await
					.map_err(|Error| Error_Common::ErrorCommon::from(Error))?
					.Is_File()
				{
					return Err(Error_Common::ErrorCommon::InvalidArgument {
						ArgumentName: "Path".to_string(),
						Reason: format!(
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

	Port.Create_Directory(path, recursive)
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
