//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge::Write::Rename: renames `OldURI` to `NewURI` with `Options` (`{overwrite}`)

/// Renames `OldURI` to `NewURI` with `Options` (`{overwrite}`).
pub async fn Fn(
	Registration: &Registration,

	OldURI: Value,

	NewURI: Value,

	Options: Value,
) -> Result<(), String> {
	RequireWritable::Fn(Registration)?;

	EnsureParentDirectory::Fn(Registration, &NewURI).await?;

	Send::Fn(
		Registration,
		"fs.rename",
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
