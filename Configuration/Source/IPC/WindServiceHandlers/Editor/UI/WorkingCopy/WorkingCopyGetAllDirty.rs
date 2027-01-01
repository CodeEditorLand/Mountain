//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::WorkingCopy::WorkingCopyGetAllDirty: list dirty URIs
//!
//! ## Contract
//!
//! - `Fn(<RunTime>) -> Result<Value, String>`: handles wire method
//!   `workingCopy:getAllDirty`; returns every dirty URI from the working-copy
//!   feature state as a JSON array.
//! - `MUST` return `Ok`; the handler has no error path (mechanism: constant
//!   `Ok` body).
//!
//! ## Limits
//!
//! - Reads in-memory state only; order is unspecified (mechanism: `GetAllDirty`
//!   iterates a set).
//! - Does not inspect editors or files on disk.

/// Returns all URIs currently marked dirty.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(RunTime: Arc<ApplicationRunTime>) -> Result<Value, String> {
	Ok(json!(
		RunTime.Environment.ApplicationState.Feature.WorkingCopy.GetAllDirty()
	))
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
