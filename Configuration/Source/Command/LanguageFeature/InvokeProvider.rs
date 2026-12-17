//! # Mountain::Command::LanguageFeature::InvokeProvider
//!
//! ## What this is
//!
//! Generic helper reducing boilerplate in language-feature command handlers:
//! resolves the run time's `LanguageFeature::Registry` provider, runs the
//! handler future, and serialises the result to JSON.
//!
//! ## What it refuses
//!
//! - Provider errors and JSON serialisation errors: converted to strings.

use std::sync::Arc;

use CommonLibrary::{
	Environment::Requires::Trait as _,
	Error::Common,
	LanguageFeature::Registry,
};
use serde_json::Value;
use tauri::{AppHandle, Manager, Wry};

use super::Validation::validate_language_feature_request;

/// A generic helper to reduce boilerplate in language feature command handlers.
pub(super) async fn invoke_provider<F, T>(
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
