//! # Mountain::IPC::WindServiceHandlers::UI::WorkSpacesGetName
//!
//! ## What this is
//!
//! Wire method `workspaces:getName`: returns the display name of the first
//! workspace folder.
//!
//! ## What it refuses
//!
//! - No folders: returns `null`.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {
	let Name = RunTime
		.Environment
		.ApplicationState
		.Workspace
		.GetWorkSpaceFolders()
		.into_iter()
		.next()
		.map(|F| F.GetDisplayName());

	Ok(Name.map(|N| json!(N)).unwrap_or(Value::Null))
}
