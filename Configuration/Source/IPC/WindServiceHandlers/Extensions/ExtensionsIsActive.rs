//! # Mountain::IPC::WindServiceHandlers::Extensions::ExtensionsIsActive
//!
//! ## What this is
//!
//! Wire method `extensions:isActive(id) -> bool`: predicate over the scanner's
//! registry (currently "scanned & present"); a future revision should consult
//! Cocoon's activation table so the answer reflects whether `activate()` ran.
//!
//! ## What it refuses
//!
//! - A missing or non-string id: `"extensions:isActive requires string id as
//!   first argument"`; lookup failures: `"extensions:isActive failed: …"`.

use std::sync::Arc;

use CommonLibrary::{
	ExtensionManagement,
	ExtensionManagement::Service::Trait as _,
};
use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let ID = Arguments
		.first()
		.and_then(|V| V.as_str())
		.ok_or_else(|| {
			"extensions:isActive requires string id as first argument"
				.to_string()
		})?
		.to_string();

	let Extension =
		RunTime.Environment.GetExtension(ID).await.map_err(|Error| {
			format!("extensions:isActive failed: {}", Error)
		})?;

	Ok(json!(Extension.is_some()))
}
