//! # LibraryMountain::Environment::Workspace::FileSystemProvider::WriteOperations::CopyImpl: copies `source` to `Target`, recursively for directories, through the typed local file-operation port

/// Copies `source` to `Target`, recursively for directories, through the
/// typed local file-operation port.
///
/// # Errors
///
/// Returns `Err` when path security rejects either path, the source is
/// missing, copying to itself, the target exists without `overwrite`, or IO
/// fails.
pub(crate) async fn Fn(
	env: &MountainEnvironment,

	source: &PathBuf,

	Target: &PathBuf,

	overwrite: bool,
) -> Result<(), Error_Common::ErrorCommon> {
	Utility::PathSecurity::Fn::Fn(&env.ApplicationState, source)?;

	Utility::PathSecurity::Fn::Fn(&env.ApplicationState, Target)?;

	let Port = Async::Adapter::New(Local::PortLocal::New());

	// Validate that source exists
	M!(Guard(
		Port.Exists(source).await.unwrap_or(false),
		Error_Common::ErrorCommon::FileSystemNotFound(source.clone())
	));

	// Prevent copying file/dir to itself (which would truncate or
	// recursively explode).
	let Source_Canonical = Port.Canonical(source).await.ok();

	if Source_Canonical.is_some()
		&& Source_Canonical == Port.Canonical(Target).await.ok()
	{
		return Err(Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "Target".to_string(),
			Reason: "Cannot copy file to itself".to_string(),
		});
	}

	M!(Guard(
		overwrite || !Port.Exists(Target).await.unwrap_or(false),
		Error_Common::ErrorCommon::FileSystemFileExists(Target.clone())
	));

	// Create target parent directory if needed (works for both file
	// and directory copies; the directory copy also creates the target
	// itself).
	match Target.parent().filter(|parent| !parent.as_os_str().is_empty()) {
		Some(target_parent) => {
			if !Port.Exists(target_parent).await.unwrap_or(false) {
				Port.Create_Directory(target_parent, true)
					.await
					.map_err(|Error| Error_Common::ErrorCommon::from(Error))?;
			}
		},

		None => {},
	}

	Port.Copy(source, Target, overwrite)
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
