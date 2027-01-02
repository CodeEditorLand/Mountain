//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge::Write::WriteFile: writes `Content` to `Resource` with `Options` (`{create, overwrite}`)

/// Writes `Content` to `Resource` with `Options` (`{create, overwrite}`).
pub async fn Fn(
	Registration: &Registration,

	Resource: Value,

	Content: Vec<u8>,

	Options: Value,
) -> Result<(), String> {
	RequireWritable::Fn(Registration)?;

	let Create = Options.get("create").and_then(Value::as_bool).unwrap_or(true);

	if Create {
		EnsureParentDirectory::Fn(Registration, &Resource).await?;
	}

	Send::Fn(
		Registration,
		"fs.writeFile",
		json!({
			"content": STANDARD.encode(&Content),
			"handle": Registration.Handle,
			"options": Options,
			"resource": Resource,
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
