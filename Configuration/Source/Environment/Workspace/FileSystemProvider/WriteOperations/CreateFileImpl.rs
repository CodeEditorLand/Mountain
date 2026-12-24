//! # LibraryMountain::Environment::Workspace::FileSystemProvider::WriteOperations::CreateFileImpl: fn

use std::{
	path::PathBuf,
	sync::atomic::{AtomicU64, Ordering},
};
use Common::{Error::Common as Error_Common, FileSystem::DTO::Type};
use serde_json::Value;
use tokio::fs;
use super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;
use super::WriteFileImpl;

/// Creates an empty file at `path` without overwriting an existing file.
///
/// # Errors
///
/// Returns `Err` when path security rejects `path`, the file already exists,
/// or IO fails.
pub(in crate::Environment::Workspace::FileSystemProvider) async fn Fn(
	env:&MountainEnvironment,

	path:&PathBuf,
) -> Result<(), Error_Common::Enum> {
	let Text = path.to_string_lossy();

	if let Some(Scheme) = super::Registry::SchemeOf(&Text) {
		let Registration =
			super::Registry::Lookup(&Scheme).ok_or_else(|| {
				Error_Common::Enum::InvalidArgument {
					ArgumentName:"Path".to_string(),

					Reason:super::Registry::UnsupportedSchemeMessage(&Scheme),
				}
			})?;

		return super::Bridge::WriteFile::Fn(
			&Registration,
			super::Registry::Components(&Text),
			Vec::new(),
			serde_json::json!({ "create": true, "overwrite": false }),
		)
		.await
		.map_err(|Reason| Error_Common::Enum::IPCError { Description:Reason });
	}

	// Use WriteFile with an empty Vec, ensuring creation without overwrite.
	// This ensures proper parent directory creation and path validation.
	WriteFileImpl::Fn(env, path, vec![], true, false).await
}
