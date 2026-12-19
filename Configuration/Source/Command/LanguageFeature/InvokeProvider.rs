//! # Mountain::Command::LanguageFeature::InvokeProvider: provider invocation helper
//!
//! ## Contract
//!
//! - `InvokeProvider(application_handle, handler) -> Result<Value, String>`:
//!   resolves the `LanguageFeature::Registry` provider from the application
//!   run time, awaits `handler(provider)`, and serialises its `Value` result
//!   to JSON.
//! - `MUST` return provider errors and serialisation errors as strings.
//!
//! ## Limits
//!
//! - Does not validate the request or retry; it invokes the single registered
//!   provider once per call.
//! - Does not guarantee that a provider is registered; `Require` supplies the
//!   run time's provider.

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	Error::Common,
	LanguageFeature::Registry,
};
use serde_json::Value;
use tauri::{AppHandle, Manager, Wry};

use super::Validation::ValidateLanguageFeatureRequest;

/// A generic helper to reduce boilerplate in language feature command handlers.
pub(super) async fn InvokeProvider<F, T>(
	application_handle:AppHandle<Wry>,

	handler:F,
) -> Result<Value, String>
where
	F: FnOnce(Arc<dyn Registry::Trait>) -> T,
	T: std::future::Future<Output = Result<Value, Common::Enum>>, {
	let run_time = application_handle
		.state::<Arc<crate::RunTime::ApplicationRunTime::ApplicationRunTime>>()
		.inner()
		.clone();

	let provider:Arc<dyn Registry::Trait> = run_time.Environment.Require();

	let result = handler(provider).await.map_err(|error| error.to_string())?;

	serde_json::to_value(result).map_err(|error| error.to_string())
}
