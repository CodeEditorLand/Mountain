//! # Mountain::IPC::WindServiceHandlers::Extensions::ExtensionsGet
//!
//! ## What this is
//!
//! Wire method `extensions:get(id)`: fetches one extension's manifest by
//! `<publisher>.<name>`; returns `null` (non-error) when the id is not in the
//! scanner's registry so callers can apply defaults cleanly.
//!
//! ## What it refuses
//!
//! - A missing or non-string id: `"extensions:get requires string id as first
//!   argument"`; lookup failures: `"extensions:get failed: …"`.

use std::sync::Arc;

use CommonLibrary::{
	ExtensionManagement,
	ExtensionManagement::Service::Trait as _,
};
use serde_json::Value;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let ID = Arguments
		.first()
		.and_then(|V| V.as_str())
		.ok_or_else(|| {
			"extensions:get requires string id as first argument".to_string()
		})?
		.to_string();

	let Extension = RunTime
		.Environment
		.GetExtension(ID)
		.await
		.map_err(|Error| format!("extensions:get failed: {}", Error))?;

	Ok(Extension.unwrap_or(Value::Null))
}
