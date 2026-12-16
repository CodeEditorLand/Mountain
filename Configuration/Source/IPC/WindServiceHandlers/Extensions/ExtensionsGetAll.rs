//! `extensions:getAll` - every scanned extension's raw
//! manifest, no `ILocalExtension` reshape. Used by tooling /
//! debug surfaces that want the full payload (extension
//! activity log, marketplace UI, audit reports). Renderer
//! consumers MUST go through `ExtensionsGetInstalled` for the
//! workbench-shaped data.

use FactoryMacro::T;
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
				T!(serde_json::to_string(First) |> Default)
					.chars()
					.take(300)
					.collect::<String>()
			);
		},

		None => {},
	}

	Ok(json!(Extensions))
}
