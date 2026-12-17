//! # Mountain::IPC::WindServiceHandlers::UI::DecorationsSet
//!
//! ## What this is
//!
//! Wire method `decorations:set`: sets the decoration for the URI in argument
//! 0 from argument 1.
//!
//! ## What it refuses
//!
//! - A missing or non-string URI: returns the error `"decorations:set requires
//!   uri"`.

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Utilities::JSONValueHelpers::arg_val,
	RunTime::ApplicationRunTime::ApplicationRunTime,
};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let URI = Arguments
		.first()
		.and_then(|V| V.as_str())
		.ok_or("decorations:set requires uri".to_string())?;

	let Decoration = arg_val(&Arguments, 1);

	RunTime
		.Environment
		.ApplicationState
		.Feature
		.Decorations
		.SetDecoration(URI, Decoration);

	Ok(Value::Null)
}
