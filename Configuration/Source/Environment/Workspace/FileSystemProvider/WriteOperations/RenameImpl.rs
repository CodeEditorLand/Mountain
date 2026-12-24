//! # LibraryMountain::Environment::Workspace::FileSystemProvider::WriteOperations::RenameImpl: fn

use std::{
	path::PathBuf,
	sync::atomic::{AtomicU64, Ordering},
};
use Common::{Error::Common as Error_Common, FileSystem::DTO::Type};
use serde_json::Value;
use tokio::fs;
use super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;

/// Renames `source` to `Target`, refusing an existing target unless
/// `overwrite`.
///
/// # Errors
///
/// Returns `Err` when path security rejects either path, the target exists
/// without `overwrite`, or the rename fails.
pub(in crate::Environment::Workspace::FileSystemProvider) async fn Fn(
	env:&MountainEnvironment,

	source:&PathBuf,

	Target:&PathBuf,

	overwrite:bool,
) -> Result<(), Error_Common::Enum> {
	Utility::PathSecurity::Fn::Fn(&env.ApplicationState, source)?;

	Utility::PathSecurity::Fn::Fn(&env.ApplicationState, Target)?;

	M!(Guard(
		overwrite || !fs::try_exists(Target).await.unwrap_or(false),
		Error_Common::Enum::FileSystemFileExists(Target.clone())
	));

	fs::rename(source, Target).await.map_err(|error| {
		Error_Common::Enum::FromStandardIOError(error, source.clone(), "Rename")
	})
}
