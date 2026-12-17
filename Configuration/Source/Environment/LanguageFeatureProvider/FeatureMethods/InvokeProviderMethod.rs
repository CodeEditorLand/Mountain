//! # Mountain::Environment::LanguageFeatureProvider::FeatureMethods::InvokeProviderMethod
//!
//! ## What this is
//!
//! Invokes a registered language provider over reverse-RPC with an explicit
//! method name instead of the `$provide{ProviderType}` convention, used for
//! prepare steps (`$prepareCallHierarchyItems`, `$prepareTypeHierarchyItems`)
//! where the prefix differs; shares `InvokeProvider::ForwardCancellable` so a
//! dropped caller future sends `CocoonService.CancelOperation`.
//!
//! ## What it refuses
//!
//! - Nothing locally: forward errors propagate as `Common::Enum`.

use CommonLibrary::Error::Common;
use serde_json::{Value, json};

use crate::ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO;

pub(crate) async fn Fn(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	registration:&ProviderRegistrationDTO,

	method:&str,

	arguments:Vec<Value>,
) -> Result<Value, Common::Enum> {
	// Extract renderer-supplied requestID from the fourth argument if present.
	let RequestIdentifier = arguments
		.get(3)
		.and_then(|v| v.as_str())
		.filter(|s| !s.is_empty())
		.map(String::from);

	let Cancellations = environment
		.ApplicationState
		.Feature
		.LanguageProviderCancellations
		.clone();

	super::InvokeProvider::ForwardCancellable(
		registration.SideCarIdentifier.clone(),
		method.to_string(),
		json!(arguments),
		Cancellations,
		RequestIdentifier,
	)
	.await
}
