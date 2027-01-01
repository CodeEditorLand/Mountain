//! # LibraryMountain::Command::LanguageFeature::Support::InvokeProvider: provider invocation helper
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
pub(in crate::Command::LanguageFeature) async fn InvokeProvider<F, T>(
	application_handle:AppHandle<Wry>,

	handler:F,
) -> Result<Value, String>
where
	F: FnOnce(Arc<dyn Registry::ContractRegistryTrait>) -> T,

	T: std::future::Future<Output = Result<Value, Error_Common::ErrorCommon>>, {

	serde_json::to_value(
		handler({
			let Eliminated:Arc<dyn Registry::ContractRegistryTrait> = application_handle
				.state::<Arc<crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime>>()
				.inner()
				.clone()
				.Environment
				.Require();

			Eliminated
		})
		.await
		.map_err(|error| error.to_string())?,
	)
	.map_err(|error| error.to_string())
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	LanguageFeature::Registry,
};

use serde_json::Value;

use tauri::{AppHandle, Manager, Wry};

use crate::Command::LanguageFeature::Support::Validation::ValidateLanguageFeatureRequest;
