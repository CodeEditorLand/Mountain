//! # Mountain::IPC::WindServiceHandlers::UI::DecorationsClear
//!
//! ## What this is
//!
//! Wire method `decorations:clear`: clears decorations for the URI in
//! argument 0.
//!
//! ## What it refuses
//!
//! - A missing or non-string URI: returns the error `"decorations:clear
//!   requires uri"`.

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
		.ok_or("decorations:clear requires uri".to_string())?;

	RunTime
		.Environment
		.ApplicationState
		.Feature
		.Decorations
		.ClearDecoration(URI);

	Ok(Value::Null)
}
