//! # LibraryMountain::Environment::Workspace::FileSystemProvider::WriteOperations::CreateFileImpl: creates an empty file at `path` without overwriting an existing file

/// Creates an empty file at `path` without overwriting an existing file.
///
/// # Errors
///
/// Returns `Err` when path security rejects `path`, the file already exists,
/// or IO fails.
pub(crate) async fn Fn(
	env: &MountainEnvironment,

	path: &PathBuf,
) -> Result<(), Error_Common::ErrorCommon> {
	let Text = path.to_string_lossy();

	if let Some(Scheme) = super::super::Registry::SchemeOf(&Text) {
		return super::super::Bridge::WriteFile::Fn(
			&super::super::Registry::Lookup(&Scheme).ok_or_else(|| {
				Error_Common::ErrorCommon::InvalidArgument {
					ArgumentName: "Path".to_string(),

					Reason: super::super::Registry::UnsupportedSchemeMessage(
						&Scheme,
					),
				}
			})?,
			super::super::Registry::Components(&Text),
			Vec::new(),
			serde_json::json!({ "create": true, "overwrite": false }),
		)
		.await
		.map_err(|Reason| {
			Error_Common::ErrorCommon::IPCError { Description: Reason }
		});
	}

	// Use WriteFile with an empty Vec, ensuring creation without overwrite.
	// This ensures proper parent directory creation and path validation.
	WriteFileImpl::Fn(env, path, vec![], true, false).await
}

use std::{
	path::PathBuf,
	sync::atomic::{AtomicU64, Ordering},
};

use Common::{Error::Common as Error_Common, FileSystem::DTO::Type};
use serde_json::Value;
use tokio::fs;

use super::{
	super::super::super::{MountainEnvironment::MountainEnvironment, Utility},
	WriteFileImpl,
};
use crate::dev_log;
