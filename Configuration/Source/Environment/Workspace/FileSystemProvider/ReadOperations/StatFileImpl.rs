//! # LibraryMountain::Environment::Workspace::FileSystemProvider::ReadOperations::StatFileImpl: returns metadata for `path` with symlink detection and ms timestamps through the typed local file-operation port

/// Returns metadata for `path` with symlink detection and ms timestamps
/// through the typed local file-operation port.
///
/// # Errors
///
/// Returns `Err` when path security rejects `path` or IO fails.
pub(crate) async fn Fn(
	env: &MountainEnvironment,

	path: &PathBuf,
) -> Result<Stat::DTOStat, Error_Common::ErrorCommon> {
	Utility::PathSecurity::Fn::Fn(&env.ApplicationState, path)?;

	let Port = Async::Adapter::New(Local::PortLocal::New());

	let Metadata = Port
		.Stat(path)
		.await
		.map_err(|Error| Error_Common::ErrorCommon::from(Error))?;

	let mut file_type = 0_u8;

	if Metadata.Is_File() {
		file_type |= Type::ContractDTOEnum::File as u8;
	}

	if Metadata.Is_Directory() {
		file_type |= Type::ContractDTOEnum::Directory as u8;
	}

	if Metadata.Symlink {
		file_type |= Type::ContractDTOEnum::SymbolicLink as u8;
	}

	Ok(Stat::DTOStat {
		CreationTime: Metadata.Created_Millis(),

		FileType: file_type,

		ModificationTime: Metadata.Modified_Millis(),

		// Permissions are not captured yet: Unix mode bits and Windows
		// attributes are not extracted, so this defaults to inherited
		// permissions.
		Permissions: None,

		Size: Metadata.Size,
	})
}

use std::path::PathBuf;

use Common::{
	Error::Common as Error_Common,
	FileSystem::DTO::{Stat, Type},
};
use Hosted::File::Port::{Async, Async::PortAsync as _, Local};

use super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
