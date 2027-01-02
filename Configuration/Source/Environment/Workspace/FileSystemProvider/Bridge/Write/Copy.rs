//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge::Write::Copy: copies `OldURI` to `NewURI` with `Options` (`{overwrite}`)

/// Copies `OldURI` to `NewURI` with `Options` (`{overwrite}`).
pub async fn Fn(
	Registration: &Registration,

	OldURI: Value,

	NewURI: Value,

	Options: Value,
) -> Result<(), String> {
	RequireWritable::Fn(Registration)?;

	if !Registration.HasCapability(Registry::CapabilityFileFolderCopy) {
		return Err(format!(
			"File system provider for scheme '{}' does not support copy",
			Registration.Scheme
		));
	}

	EnsureParentDirectory::Fn(Registration, &NewURI).await?;

	Send::Fn(
		Registration,
		"fs.copy",
		json!({
			"handle": Registration.Handle,
			"newUri": NewURI,
			"oldUri": OldURI,
			"options": Options,
		}),
		WriteTimeoutMilliseconds::Const,
	)
	.await
	.map(|_| ())
}

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use Common::FileSystem::DTO::{Stat, Type};

use super::super::{
	super::Registry::{self, Registration},
	EnsureParentDirectory,
	RequireWritable,
	Send,
	WriteTimeoutMilliseconds,
};
