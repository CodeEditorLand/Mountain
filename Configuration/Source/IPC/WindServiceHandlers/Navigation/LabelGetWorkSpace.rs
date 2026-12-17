//! # Mountain::IPC::WindServiceHandlers::Navigation::LabelGetWorkSpace
//!
//! ## What this is
//!
//! Display label for the current workspace's root folder: prefers the explicit
//! `Name` (`.code-workspace`'s `name` field), otherwise the trailing path
//! segment of the URI (or the full URI as last resort).
//!
//! ## What it refuses
//!
//! - Nothing locally: no folder yields the default empty string.

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {
	let Label = M!(RunTime
		.Environment
		.ApplicationState
		.Workspace
		.GetWorkSpaceFolders()
		.into_iter()
		.next()
		.map(|F| {
			if !F.Name.is_empty() {
				F.Name
			} else {
				F.URI
					.path_segments()
					.and_then(|mut S| S.next_back())
					.map(|S| S.to_owned())
					.unwrap_or_else(|| F.URI.to_string())
			}
		})
		|> Default);

	Ok(Value::String(Label))
}
