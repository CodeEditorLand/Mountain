//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::WorkingCopy::WorkingCopyIsDirty: report whether a URI is dirty
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `workingCopy:isDirty`; returns `true` when the URI in argument 0 is in the
//!   dirty set, `false` otherwise.
//! - Refuses a missing or non-string URI by returning `"workingCopy:isDirty
//!   requires uri"` (mechanism: `Option`/`ok_or`).
//!
//! ## Limits
//!
//! - An unmarked URI reports `false`; the handler does not distinguish "clean"
//!   from "unknown".
//! - Reads in-memory state only.

/// Returns whether the URI in argument 0 is marked dirty.
///
/// # Errors
///
/// Returns `workingCopy:isDirty requires uri` when argument 0 is missing or
/// not a string.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	Ok(json!(
		RunTime.Environment.ApplicationState.Feature.WorkingCopy.IsDirty(
			Arguments
				.first()
				.and_then(|V| V.as_str())
				.ok_or("workingCopy:isDirty requires uri".to_string())?
		)
	))
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
