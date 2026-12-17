//! # Mountain::IPC::WindServiceHandlers::Model::TextfileRead
//!
//! ## What this is
//!
//! Wire method `textFile:read`: reads a text file verbatim from disk without
//! registering a `DocumentStateDTO` (for tooling paths such as import
//! resolvers and settings inspectors).
//!
//! ## What it refuses
//!
//! - Missing path: `"textFile:read requires path as first argument"`; read
//!   errors: `"textFile:read failed: …"`.

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(
	_runtime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let Path = M!(
		Arguments
			|> First
			|> Texted
			|> Require("textFile:read requires path as first argument")
	)?;

	tokio::fs::read_to_string(Path)
		.await
		.map(Value::String)
		.map_err(|Error| format!("textFile:read failed: {}", Error))
}
