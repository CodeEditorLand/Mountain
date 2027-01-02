//! # LibraryMountain::Environment::Workspace::FileSystemProvider::WriteOperations::RenameImpl: renames `source` to `Target` through the typed local file-operation port, refusing an existing target unless `overwrite`

/// Renames `source` to `Target` through the typed local file-operation port,
/// refusing an existing target unless `overwrite`.
///
/// # Errors
///
/// Returns `Err` when path security rejects either path, the target exists
/// without `overwrite`, or the rename fails.
pub(crate) async fn Fn(
	env: &MountainEnvironment,

	source: &PathBuf,

	Target: &PathBuf,

	overwrite: bool,
) -> Result<(), Error_Common::ErrorCommon> {
	Utility::PathSecurity::Fn::Fn(&env.ApplicationState, source)?;

	Utility::PathSecurity::Fn::Fn(&env.ApplicationState, Target)?;

	let Port = Async::Adapter::New(Local::PortLocal::New());

	M!(Guard(
		overwrite || !Port.Exists(Target).await.unwrap_or(false),
		Error_Common::ErrorCommon::FileSystemFileExists(Target.clone())
	));

	Port.Rename(source, Target, overwrite)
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
