//! # LibraryMountain::Environment::Workspace::FileSystemProvider::ReadOperations::ReadDirectoryImpl: fn

/// Lists entries in directory `path` through the typed local file-operation
/// port.
///
/// # Errors
///
/// Returns `Err` when path security rejects `path`, the path is not a
/// directory, or IO fails.
pub(crate) async fn Fn(
	env:&MountainEnvironment,

	path:&PathBuf,
) -> Result<Vec<(String, Type::Enum)>, Error_Common::Enum> {

	Utility::PathSecurity::Fn::Fn(&env.ApplicationState, path)?;

	let Port = Async::Adapter::New(Local::Struct::New());

	// Validate that the path exists and is a directory
	let Metadata = Port
		.Stat(path)
		.await
		.map_err(|Error| Error_Common::Enum::from(Error))?;

	M!(Guard(
		Metadata.Is_Directory(),

		Error_Common::Enum::InvalidArgument {
			ArgumentName:"Path".to_string(),
			Reason:format!(
				"Cannot read directory: path is not a directory: {}",

				path.display()
			),
		}
	));

	let Entries = Port
		.Read_Directory(path)
		.await
		.map_err(|Error| Error_Common::Enum::from(Error))?;

	Ok(Entries
		.into_iter()
		.map(|Each| {
			let Entry_Type = match Each.Kind {
				Entry_Kind::Enum::File => Type::Enum::File,

				Entry_Kind::Enum::Directory => Type::Enum::Directory,

				Entry_Kind::Enum::Symbolic_Link => Type::Enum::SymbolicLink,

				Entry_Kind::Enum::Unknown => Type::Enum::Unknown,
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

use Hosted::File::Port::{Async, Async::Trait as _, Entry_Kind, Local};

use super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
