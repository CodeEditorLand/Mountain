//! Wire method: `configuration:update`.

use std::sync::Arc;

use serde_json::Value;

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	use CommonLibrary::{
		Configuration,
		Configuration::{
			DTO::{Overrides, Target},
			Provider::Trait as _,
		},
		Environment::Requires::Trait as _,
	};

	let key = Arguments
		.get(0)
		.ok_or("Missing configuration key".to_string())?
		.as_str()
		.ok_or("Configuration key must be a string".to_string())?;

	let value = Arguments
		.get(1)
		.ok_or("Missing configuration value".to_string())?
		.clone();

	let provider:Arc<dyn Configuration::Provider::Trait> =
		RunTime.Environment.Require();

	provider
		.UpdateConfigurationValue(
			key.to_string(),
			value,
			Target::Enum::User,
			Overrides::Struct::default(),
			None,
		)
		.await
		.map_err(|Error| {
			format!("Failed to update configuration: {}", Error)
		})?;

	dev_log!("config", "updated: {}", key);

	// Notify Cocoon so `vscode.workspace.onDidChangeConfiguration` fires
	// for extensions that react to config changes (rust-analyzer, ESLint,
	// Prettier, etc.). Send `keys: [key]` - the shape Configuration.ts
	// expects to invalidate the affected cache entries. Fire-and-forget.
	let _ = crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),
		"configuration.change".to_string(),
		serde_json::json!({ "keys": [key] }),
	)
	.await;

	Ok(Value::Null)
}
