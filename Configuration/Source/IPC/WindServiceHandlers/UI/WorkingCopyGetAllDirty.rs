//! # Mountain::IPC::WindServiceHandlers::UI::WorkingCopyGetAllDirty
//!
//! ## What this is
//!
//! Wire method `workingCopy:getAllDirty`: returns all dirty working copies
//! from the run time's application state.
//!
//! ## What it refuses
//!
//! - Nothing at this level: pure read of shared state.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {
	let Dirty =
		RunTime.Environment.ApplicationState.Feature.WorkingCopy.GetAllDirty();

	Ok(json!(Dirty))
}
