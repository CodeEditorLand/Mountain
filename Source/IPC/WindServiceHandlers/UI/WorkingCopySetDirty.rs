//! Wire method: `workingCopy:setDirty`.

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
	let URI = Arguments
		.first()
		.and_then(|V| V.as_str())
		.ok_or("workingCopy:setDirty requires uri".to_string())?;

	let Dirty = arg_bool_true(&Arguments, 1);

	RunTime
		.Environment
		.ApplicationState
		.Feature
		.WorkingCopy
		.SetDirty(URI, Dirty);

	Ok(Value::Null)
}
