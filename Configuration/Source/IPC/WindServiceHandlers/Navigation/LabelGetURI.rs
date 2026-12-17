//! # Mountain::IPC::WindServiceHandlers::Navigation::LabelGetURI
//!
//! ## What this is
//!
//! Wire method `label:getUri`: resolves a display label for a URI by stripping
//! `file://`; with `Relative = true` it also trims the first workspace-folder
//! prefix so the user sees `Source/main.rs`.
//!
//! ## What it refuses
//!
//! - A missing or non-string URI: `"label:getUri requires uri"`.

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let URI = Arguments
		.first()
		.and_then(|V| V.as_str())
		.ok_or("label:getUri requires uri".to_string())?
		.to_owned();

	let Relative = (Arguments)
		.get(1)
		.and_then(::serde_json::Value::as_bool)
		.unwrap_or(false);

	if !Relative {
		let Label = match URI.strip_prefix("file://") {
			Some(stripped) => stripped.to_owned(),

			None => URI.clone(),
		};

		return Ok(Value::String(Label));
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

	let Label = if !RootPath.is_empty() && RawPath.starts_with(&RootPath) {
		RawPath[RootPath.len()..].trim_start_matches('/').to_owned()
	} else {
		RawPath
	};

	Ok(Value::String(Label))
}
