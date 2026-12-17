//! # Mountain::IPC::WindServiceHandlers::Extensions::ExtensionsGetAll
//!
//! ## What this is
//!
//! Wire method `extensions:getAll`: every scanned extension's raw manifest with
//! no `ILocalExtension` reshape, for tooling/debug surfaces (activity log,
//! marketplace UI, audit reports); renderer consumers must use
//! `ExtensionsGetInstalled` for workbench-shaped data.
//!
//! ## What it refuses
//!
//! - Lookup failures: `"extensions:getAll failed: …"`.

use std::sync::Arc;

use CommonLibrary::{
	ExtensionManagement,
	ExtensionManagement::Service::Trait as _,
};
use serde_json::{Value, json};

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {
	let Extensions = RunTime
		.Environment
		.GetExtensions()
		.await
		.map_err(|Error| format!("extensions:getAll failed: {}", Error))?;

	dev_log!(
		"extensions",
		"extensions:getAll returning {} extensions",
		Extensions.len()
	);

	match Extensions.first() {
		Some(First) => {
			dev_log!(
				"extensions",
				"extensions:getAll sample: {}",
				M!(serde_json::to_string(First) |> Default)
					.chars()
					.take(300)
					.collect::<String>()
			);
		},

		None => {},
	}

	Ok(json!(Extensions))
}
