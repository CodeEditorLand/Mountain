//! # LibraryMountain::Environment::Workspace::FileSystemProvider::ReadOperations::ReadDirectoryImpl: lists entries in directory `path` through the typed local file-operation port

/// Lists entries in directory `path` through the typed local file-operation
/// port.
///
/// # Errors
///
/// Returns `Err` when path security rejects `path`, the path is not a
/// directory, or IO fails.
pub(crate) async fn Fn(
	env: &MountainEnvironment,

	path: &PathBuf,
) -> Result<Vec<(String, Type::ContractDTOEnum)>, Error_Common::ErrorCommon> {
	Utility::PathSecurity::Fn::Fn(&env.ApplicationState, path)?;

	let Port = Async::Adapter::New(Local::PortLocal::New());

	// Validate that the path exists and is a directory
	let Metadata = Port
		.Stat(path)
		.await
		.map_err(|Error| Error_Common::ErrorCommon::from(Error))?;

	M!(Guard(
		Metadata.Is_Directory(),
		Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "Path".to_string(),
			Reason: format!(
				"Cannot read directory: path is not a directory: {}",
				path.display()
			),
		}
	));

	let Entries = Port
		.Read_Directory(path)
		.await
		.map_err(|Error| Error_Common::ErrorCommon::from(Error))?;

	Ok(Entries
		.into_iter()
		.map(|Each| {
			let Entry_Type = match Each.Kind {
				Entry_Kind::PortEntry_Kind::File => Type::ContractDTOEnum::File,

				Entry_Kind::PortEntry_Kind::Directory => {
					Type::ContractDTOEnum::Directory
				},

				Entry_Kind::PortEntry_Kind::Symbolic_Link => {
					Type::ContractDTOEnum::SymbolicLink
				},

				Entry_Kind::PortEntry_Kind::Unknown => {
					Type::ContractDTOEnum::Unknown
				},
			};

			(Each.Name, Entry_Type)
		})
		.collect())
}

use std::path::PathBuf;

use Common::{
	Error::Common as Error_Common,
	FileSystem::DTO::{Stat, Type},
};
use Hosted::File::Port::{Async, Async::PortAsync as _, Entry_Kind, Local};

use super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
