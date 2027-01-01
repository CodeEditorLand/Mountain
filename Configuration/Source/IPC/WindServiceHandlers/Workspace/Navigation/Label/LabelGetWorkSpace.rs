//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::Navigation::Label::LabelGetWorkSpace: workspace root label
//!
//! ## Contract
//!
//! - `Fn(Arc<ApplicationRunTime>) -> Result<Value, String>`: returns the
//!   display label for the first workspace folder; a non-empty `Name` wins,
//!   otherwise the URI's last path segment, otherwise the full URI.
//! - Refuses no folder by returning the empty string (mechanism: `M!` `|>
//!   Default`).
//!
//! ## Limits
//!
//! - Considers only the first workspace folder; never returns `Err`; does not
//!   decode percent escapes.

/// Returns the display label for the first workspace folder, or an empty
/// string when no folder exists.
///
/// Always returns `Ok`.
pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {

	Ok(Value::String(M!(RunTime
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
		|> Default)))
}

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
