//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge::Write::Copy: fn

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use Common::FileSystem::DTO::{Stat, Type};
use super::super::super::Registry::{self, Registration};
use super::super::EnsureParentDirectory;
use super::super::RequireWritable;
use super::super::Send;
use super::super::WriteTimeoutMilliseconds;

/// Copies `OldUri` to `NewUri` with `Options` (`{overwrite}`).
pub async fn Fn(
	Registration:&Registration,

	OldUri:Value,

	NewUri:Value,

	Options:Value,
) -> Result<(), String> {
	RequireWritable::Fn(Registration)?;

	if !Registration.HasCapability(Registry::CapabilityFileFolderCopy) {
		return Err(format!(
			"File system provider for scheme '{}' does not support copy",
			Registration.Scheme
		));
	}

	EnsureParentDirectory::Fn(Registration, &NewUri).await?;

	Send::Fn(
		Registration,
		"fs.copy",
		json!({
			"handle": Registration.Handle,
			"newUri": NewUri,
			"oldUri": OldUri,
			"options": Options,
		}),
		WriteTimeoutMilliseconds::Const,
	)
	.await
	.map(|_| ())
}
