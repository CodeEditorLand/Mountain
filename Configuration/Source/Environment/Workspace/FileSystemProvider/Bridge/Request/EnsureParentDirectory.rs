//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge::Request::EnsureParentDirectory: ensures the parent directory of `Resource` exists, creating missing ancestors recursively

/// Ensures the parent directory of `Resource` exists, creating missing
/// ancestors recursively.
pub async fn Fn(
	Registration: &Registration,

	Resource: &Value,
) -> Result<(), String> {
	let Path = Resource.get("path").and_then(Value::as_str).unwrap_or("");

	let Trimmed = Path.trim_end_matches('/');

	let Some(Index) = Trimmed.rfind('/') else {
		return Ok(());
	};

	let RawParent = &Trimmed[..Index];

	if RawParent.is_empty() && !Trimmed.starts_with('/') {
		return Ok(());
	}

	let ParentPath = match RawParent.is_empty() {
		true => "/",

		false => RawParent,
	};

	if ParentPath == "/" {
		return Ok(());
	}

	let mut Parent = Resource.clone();

	if let Some(Object) = Parent.as_object_mut() {
		Object
			.insert("path".to_string(), Value::String(ParentPath.to_string()));

		Object.insert("query".to_string(), Value::String(String::new()));

		Object.insert("fragment".to_string(), Value::String(String::new()));
	}

	CreateDirectory::Fn(Registration, Parent, true).await
}

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use Common::FileSystem::DTO::{Stat, Type};

use super::super::{
	super::Registry::{self, Registration},
	CreateDirectory,
};
