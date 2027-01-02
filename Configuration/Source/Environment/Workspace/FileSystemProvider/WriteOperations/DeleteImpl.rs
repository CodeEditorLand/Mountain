//! # LibraryMountain::Environment::Workspace::FileSystemProvider::WriteOperations::DeleteImpl: deletes a file or directory at `path`, recursively when `recursive`, through the typed local file-operation port

/// Deletes a file or directory at `path`, recursively when `recursive`,
/// through the typed local file-operation port.
///
/// `use_trash` moves the path to the OS trash first and falls back to direct
/// deletion when the host trash command is unavailable. A missing path returns
/// `Ok(())`.
///
/// # Errors
///
/// Returns `Err` when path security rejects `path` or deletion fails.
pub(crate) async fn Fn(
	env: &MountainEnvironment,

	path: &PathBuf,

	recursive: bool,

	use_trash: bool,
) -> Result<(), Error_Common::ErrorCommon> {
	Utility::PathSecurity::Fn::Fn(&env.ApplicationState, path)?;

	if use_trash {
		match crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::MoveItemToTrash::Fn(
			vec![serde_json::json!(path.to_string_lossy())],
		)
		.await
		{
			Ok(Value) if Value.as_bool() == Some(true) => {
				return Ok(());
			},

			Other => {
				dev_log!(
					"file",

					"warn: [FileSystemProvider] trash for {} unavailable ({:?}); \
					 deleting directly",
					path.display(),

					Other
				);
			},
		}
	}

	let Port = Async::Adapter::New(Local::PortLocal::New());

	match Port.Delete(path, recursive).await {
		Ok(()) => Ok(()),

		// Idempotent success
		Err(Hosted::File::Port::Error::PortErrorEnum::Not_Found(_)) => Ok(()),

		Err(Error) => Err(Error_Common::ErrorCommon::from(Error)),
	}
}

use std::path::PathBuf;

use Common::Error::Common as Error_Common;
use Hosted::File::Port::{Async, Async::PortAsync as _, Local};
use serde_json::Value;

use super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
use crate::dev_log;
