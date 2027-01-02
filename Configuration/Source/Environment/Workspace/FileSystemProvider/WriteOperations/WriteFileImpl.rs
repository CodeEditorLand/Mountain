//! # LibraryMountain::Environment::Workspace::FileSystemProvider::WriteOperations::WriteFileImpl: writes `content` to `path` with create/overwrite semantics through the local file-operation port and atomic replacement

/// Writes `content` to `path` with create/overwrite semantics through the
/// typed local file-operation port and the shared atomic replacement writer.
///
/// # Errors
///
/// Returns `Err` when path security rejects `path`, `content` exceeds 1 GB,
/// the target exists without `overwrite`, the target is missing without
/// `create`, or IO fails.
pub(crate) async fn Fn(
	env: &MountainEnvironment,

	path: &PathBuf,

	content: Vec<u8>,

	create: bool,

	overwrite: bool,
) -> Result<(), Error_Common::ErrorCommon> {
	Utility::PathSecurity::Fn::Fn(&env.ApplicationState, path)?;

	// Validate that Content is not excessively large to prevent memory issues
	if content.len() > 1024 * 1024 * 1024 {
		// 1 GB limit
		return Err(Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "Content".to_string(),
			Reason: "Content exceeds maximum size limit of 1GB".to_string(),
		});
	}

	let Port = Async::Adapter::New(Local::PortLocal::New());

	let path_exists = Port.Exists(path).await.unwrap_or(false);

	if path_exists && !overwrite {
		return Err(Error_Common::ErrorCommon::FileSystemFileExists(
			path.clone(),
		));
	}

	M!(Guard(
		path_exists || create,
		Error_Common::ErrorCommon::FileSystemNotFound(path.clone())
	));

	// Create parent directories if they don't exist
	match path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
		Some(parent_directory) => {
			if !Port.Exists(parent_directory).await.unwrap_or(false) {
				Port.Create_Directory(parent_directory, true)
					.await
					.map_err(|Error| Error_Common::ErrorCommon::from(Error))?;
			}
		},

		None => {},
	}

	// Shared atomic replacement: unique sibling temporary + rename, so an
	// interrupted write leaves the previous file intact.
	Port.Atomic_Replace(path, &content)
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
