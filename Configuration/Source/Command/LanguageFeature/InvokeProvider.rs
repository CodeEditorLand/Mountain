//! # Mountain::Command::LanguageFeature::InvokeProvider: provider invocation helper
//!
//! ## Contract
//!
//! - `InvokeProvider(application_handle, handler) -> Result<Value, String>`:
//!   resolves the `LanguageFeature::Registry` provider from the application run
//!   time, awaits `handler(provider)`, and serialises its `Value` result to
//!   JSON.
//! - `MUST` return provider errors and serialisation errors as strings.
//!
//! ## Limits
//!
//! - Does not validate the request or retry; it invokes the single registered
//!   provider once per call.
//! - Does not guarantee that a provider is registered; `Require` supplies the
//!   run time's provider.
//! - Panics when no `Arc<ApplicationRunTime>` is managed in Tauri state.

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	LanguageFeature::Registry,
};
use serde_json::Value;
use tauri::{AppHandle, Manager, Wry};

use super::Validation::ValidateLanguageFeatureRequest;

/// Resolves the registered language-feature provider from the application
/// state, awaits `handler(provider)`, and serialises the handler's `Value`
/// result to JSON.
///
/// # Errors
///
/// Returns an error string when the handler's provider call fails or the
/// result cannot be serialised.
///
/// # Panics
///
/// Panics when no `Arc<ApplicationRunTime>` is managed in Tauri state.
pub(super) async fn InvokeProvider<F, T>(
	application_handle:AppHandle<Wry>,

	handler:F,
) -> Result<Value, String>
where
	F: FnOnce(Arc<dyn Registry::Trait>) -> T,
	T: std::future::Future<Output = Result<Value, Error_Common::Enum>>, {
	let run_time = application_handle
		.state::<Arc<crate::RunTime::ApplicationRunTime::ApplicationRunTime>>()
		.inner()
		.clone();

	let result = handler({
		let Eliminated:Arc<dyn Registry::Trait> =
			run_time.Environment.Require();
		Eliminated
	})
	.await
	.map_err(|error| error.to_string())?;

	serde_json::to_value(result).map_err(|error| error.to_string())
}
