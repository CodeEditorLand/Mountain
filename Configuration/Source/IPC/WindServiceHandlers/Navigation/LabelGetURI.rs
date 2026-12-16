//! Resolve a human-readable display label for a URI. Two modes:
//!
//! - `Relative=false`: strip the `file://` scheme and return the raw absolute
//!   path.
//! - `Relative=true`: same, then trim the workspace-folder prefix so the user
//!   sees `Source/main.rs` instead of `/Volumes/.../Mountain/Source/main.rs`.

use FactoryMacro::T;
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

	let WorkspaceRoot = T!(RunTime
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
