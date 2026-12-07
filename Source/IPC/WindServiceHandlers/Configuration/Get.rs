//! Wire method: `configuration:get`.

use std::sync::Arc;

use CommonLibrary::Configuration::DTO::Overrides;
use serde_json::Value;

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	use CommonLibrary::{
		Configuration,
		Configuration::{DTO::Overrides::Struct, Provider::Trait as _},
		Environment::Requires::Trait as _,
	};

	let key = Arguments
		.get(0)
		.ok_or("Missing configuration key".to_string())?
		.as_str()
		.ok_or("Configuration key must be a string".to_string())?;

	let provider:Arc<dyn Configuration::Provider::Trait> =
		RunTime.Environment.Require();

	let value = provider
		.GetConfigurationValue(
			Some(key.to_string()),
			Overrides::Struct::default(),
		)
		.await
		.map_err(|Error| format!("Failed to get configuration: {}", Error))?;

	dev_log!("config", "get: {} = {:?}", key, value);

	Ok(value)
}
