//! # CreateEffectForRequest::Configuration::Operation::InspectValue: configuration inspect

/// Inspects one configuration key for the requested overrides.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Configuration) async fn Fn(
	run_time: &Arc<ApplicationRunTime>,

	Key: String,

	Overrides: Overrides::DTOOverrides,
) -> Result<Value, String> {
	let provider: Arc<dyn Configuration::Inspector::ConfigurationInspector> =
		run_time.Environment.Require();

	let result = provider.InspectConfigurationValue(Key, Overrides).await;

	M!(result
		.map(|Inspection| {
			Inspection
				.map(|Inspection| {
					serde_json::to_value(Inspection).unwrap_or(Value::Null)
				})
				.unwrap_or(Value::Null)
		})
		|> Text)
}

use std::sync::Arc;

use Common::{
	Configuration,
	Configuration::{DTO::Overrides, Inspector::ConfigurationInspector as _},
	Environment::Requires::EnvironmentRequires as _,
};
use serde_json::Value;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
