//! # Mountain::IPC::WindServiceHandlers::UI::WorkingCopyIsDirty
//!
//! ## What this is
//!
//! Wire method `workingCopy:isDirty`: reports whether the working copy for
//! the URI in argument 0 is dirty.
//!
//! ## What it refuses
//!
//! - A missing or non-string URI: returns the error `"workingCopy:isDirty
//!   requires uri"`.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let URI = Arguments
		.first()
		.and_then(|V| V.as_str())
		.ok_or("workingCopy:isDirty requires uri".to_string())?;

	let IsDirty =
		RunTime.Environment.ApplicationState.Feature.WorkingCopy.IsDirty(URI);

	Ok(json!(IsDirty))
}
