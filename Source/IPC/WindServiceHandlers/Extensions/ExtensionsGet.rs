//! `extensions:get(id)` - fetch a single extension's manifest
//! by `<publisher>.<name>` identifier. Returns `null` when the
//! id isn't in the scanner's registry; non-error outcome so
//! callers can `?? defaults` cleanly without an `unwrap`.

use std::sync::Arc;

use CommonLibrary::ExtensionManagement;

use CommonLibrary::ExtensionManagement::Service::Trait as _;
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
