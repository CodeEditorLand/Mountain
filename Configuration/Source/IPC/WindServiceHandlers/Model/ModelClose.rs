//! # Mountain::IPC::WindServiceHandlers::Model::ModelClose
//!
//! ## What this is
//!
//! Wire method `model:close`: drops the entry from
//! `ApplicationState.Feature.Documents`; idempotent for already-closed URIs.
//!
//! ## What it refuses
//!
//! - A missing or non-string URI: returns the error `"model:close requires
//!   uri"`.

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
		.ok_or("model:close requires uri".to_string())?;

	RunTime.Environment.ApplicationState.Feature.Documents.Remove(URI);

	Ok(Value::Null)
}
