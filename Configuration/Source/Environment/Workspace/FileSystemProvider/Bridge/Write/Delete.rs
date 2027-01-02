//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge::Write::Delete: deletes `Resource` with `Options` (`{recursive, useTrash}`)

/// Deletes `Resource` with `Options` (`{recursive, useTrash}`).
pub async fn Fn(
	Registration: &Registration,

	Resource: Value,

	mut Options: Value,
) -> Result<(), String> {
	RequireWritable::Fn(Registration)?;

	// A provider without the Trash capability falls back to a normal delete,
	// matching `IFileService.del`'s capability check.
	if Options.get("useTrash").and_then(Value::as_bool).unwrap_or(false)
		&& !Registration.HasCapability(Registry::CapabilityTrash)
	{
		if let Some(Object) = Options.as_object_mut() {
			Object.insert("useTrash".to_string(), Value::Bool(false));
		}
	}

	Send::Fn(
		Registration,
		"fs.delete",
		json!({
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
	RequireWritable,
	Send,
	WriteTimeoutMilliseconds,
};
