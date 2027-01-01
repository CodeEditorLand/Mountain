//! # CreateEffectForRequest::Configuration::Operation::UpdateConfigurationValueAndNotify: configuration update

/// Updates a configuration value through the provider. The provider itself
/// emits `sky://configuration/changed` and sends Cocoon the full configuration
/// snapshot plus change as `configuration.changed` once per successful write;
/// this effect does not duplicate either notification.
///
/// # Errors
///
/// Returns `Err(String)` when the provider update fails; emit and
/// notification failures are logged and do not change the result.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Configuration) async fn Fn(
	run_time:Arc<ApplicationRunTime>,

	Request:ConfigurationRequest,

	_log_prefix:&str,
) -> Result<Value, String> {

	let provider:Arc<dyn Configuration::Provider::ConfigurationProvider> =
		run_time.Environment.Require();

	// Initialized -> ValueUpdated: the provider persists the value (or updates
	// the in-memory layer), re-merges the effective configuration and notifies
	// Sky and Cocoon exactly once.
	let result = provider
		.UpdateConfigurationValue(
			Request.Key,

			Request.Value,

			Request.Target,

			Request.Overrides,

			Request.ScopeToLanguage,
		)
		.await;

	M!(result.map(|_| json!(null)) |> Text)
}

use std::sync::Arc;

use Common::{
	Configuration,
	Configuration::Provider::ConfigurationProvider as _,
	Environment::Requires::EnvironmentRequires as _,
};

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;

use super::super::Request::ConfigurationRequest::RequestConfigurationRequest as ConfigurationRequest;
