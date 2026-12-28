//! # CreateEffectForRequest::Configuration::Operation::InspectValue: configuration inspect

/// Inspects one configuration key for the requested overrides.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Configuration) async fn Fn(
	run_time:&Arc<ApplicationRunTime>,

	Key:String,

	Overrides:Overrides::Struct,
) -> Result<Value, String> {

	let provider:Arc<dyn Configuration::Inspector::Trait> =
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
	Configuration::{DTO::Overrides, Inspector::Trait as _},
	Environment::Requires::Trait as _,
};

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;
