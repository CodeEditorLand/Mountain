//! # Mountain::IPC::WindServiceHandlers::UI::WorkingCopySetDirty
//!
//! ## What this is
//!
//! Wire method `workingCopy:setDirty`: marks the URI in argument 0 dirty or
//! clean per argument 1 (default `true`) on the working-copy feature state.
//!
//! ## What it refuses
//!
//! - A missing or non-string URI: `"workingCopy:setDirty requires uri"`.

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Utilities::JSONValueHelpers::arg_bool_true,
	RunTime::ApplicationRunTime::ApplicationRunTime,
};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let URI = M!(
		Arguments
			|> First
			|> Texted
			|> Require("workingCopy:setDirty requires uri")
	)?;

	let Dirty = arg_bool_true(&Arguments, 1);

	RunTime
		.Environment
		.ApplicationState
		.Feature
		.WorkingCopy
		.SetDirty(URI, Dirty);

	Ok(Value::Null)
}
