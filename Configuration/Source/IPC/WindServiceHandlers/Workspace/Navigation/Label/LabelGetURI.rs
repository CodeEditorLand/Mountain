//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::Navigation::Label::LabelGetURI: URI display label
//!
//! ## Contract
//!
//! - `Fn(Arc<ApplicationRunTime>, Vec<Value>) -> Result<Value, String>`:
//!   returns the URI from slot 0 with `file://` stripped; when slot 1 is
//!   `true`, also trims the first workspace-folder prefix and leading `/`.
//! - Refuses `Fn` ... `Arguments` ... when slot 0 is missing or not a string:
//!   `Err("label:getUri requires uri")` (mechanism: `Option::ok_or` on
//!   `Result`).
//!
//! ## Limits
//!
//! - Trims by string prefix, not path component; considers only the first
//!   workspace folder; a non-boolean slot 1 is treated as `false`.

/// Returns the display label for the URI in slot 0, optionally trimmed to the
/// first workspace folder.
///
/// # Errors
///
/// Returns `Err` when the first argument is missing or not a string.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let URI = Arguments
		.first()
		.and_then(|V| V.as_str())
		.ok_or("label:getUri requires uri".to_string())?
		.to_owned();

	if !(Arguments)
		.get(1)
		.and_then(::serde_json::Value::as_bool)
		.unwrap_or(false)
	{
		return Ok(Value::String(match URI.strip_prefix("file://") {
			Some(stripped) => stripped.to_owned(),

			None => URI.clone(),
		}));
	}

	let WorkspaceRoot = M!(RunTime
		.Environment
		.ApplicationState
		.Workspace
		.GetWorkSpaceFolders()
		.into_iter()
		.next()
		.map(|F| F.URI.to_string())
		|> Default);

	let RawPath = match URI.strip_prefix("file://") {
		Some(stripped) => stripped.to_owned(),

		None => URI.clone(),
	};

	let RootPath = match WorkspaceRoot.strip_prefix("file://") {
		Some(stripped) => stripped.to_owned(),

		None => WorkspaceRoot,
	};

	Ok(Value::String(
		if !RootPath.is_empty() && RawPath.starts_with(&RootPath) {
			RawPath[RootPath.len()..].trim_start_matches('/').to_owned()
		} else {
			RawPath
		},
	))
}

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
