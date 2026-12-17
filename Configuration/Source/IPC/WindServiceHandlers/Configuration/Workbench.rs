//! # Mountain::IPC::WindServiceHandlers::Configuration::Workbench
//!
//! ## What this is
//!
//! Wire method `workbench:getConfigurationValue`: returns the merged workbench
//! configuration with default overrides via the configuration provider.
//!
//! ## What it refuses
//!
//! - Provider failures: `"Failed to get workbench configuration: …"`.

use std::sync::Arc;

use CommonLibrary::Configuration::DTO::Overrides;
use serde_json::Value;

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	_Arguments:Vec<Value>,
) -> Result<Value, String> {
	use CommonLibrary::{
		Configuration,
		Configuration::{DTO::Overrides::Struct, Provider::Trait as _},
		Environment::Requires::Trait as _,
	};

	let provider:Arc<dyn Configuration::Provider::Trait> =
		RunTime.Environment.Require();

	let config = provider
		.GetConfigurationValue(None, Overrides::Struct::default())
		.await
		.map_err(|Error| {
			format!("Failed to get workbench configuration: {}", Error)
		})?;

	dev_log!("config", "workbench config retrieved");

	Ok(config)
}
