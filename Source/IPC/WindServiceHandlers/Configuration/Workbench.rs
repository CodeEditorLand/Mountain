//! Wire method: `workbench:getConfigurationValue`.

use CommonLibrary::Configuration::DTO::Overrides;
use std::sync::Arc;

use serde_json::Value;

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	_Arguments:Vec<Value>,
) -> Result<Value, String> {
	use CommonLibrary::{
		Configuration,
	Configuration::{
			Provider::Trait as _,
			DTO::Overrides::Struct,
		},
		Environment::Requires,
	};

	let provider:Arc<dyn Configuration::Provider::Trait> = RunTime.Environment.Require();

	let config = provider
		.GetConfigurationValue(None, Overrides::Struct::default())
		.await
		.map_err(|Error| {
			format!("Failed to get workbench configuration: {}", Error)
		})?;

	dev_log!("config", "workbench config retrieved");

	Ok(config)
}
