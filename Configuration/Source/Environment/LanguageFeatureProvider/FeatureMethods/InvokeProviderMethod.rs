//! # Mountain::Environment::LanguageFeatureProvider::FeatureMethods::InvokeProviderMethod: invokes a provider under an explicit RPC method
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <Registration>, <Method>, <Arguments>) -> Result<Value,
//!   Error_Common::Enum>`: forwards `json!(<Arguments>)` to `<Method>` on the
//!   registration's sidecar through `InvokeProvider::ForwardCancellable`; a
//!   non-empty string at argument index 3 becomes the renderer request id.
//! - `MUST NOT` derive the RPC name from `ProviderType`; the caller supplies
//!   the exact method (for example `$prepareCallHierarchyItems`).
//! - Refuses a cancelled request, a Vine error or a task join error as
//!   `Error_Common::Enum::IPCError` (mechanism: `Result` returned by
//!   `ForwardCancellable`, propagated with `?`).
//!
//! ## Limits
//!
//! - Does not validate `<Method>` or the reply; the sidecar JSON value is
//!   returned as-is.
//! - Does not inspect `<Arguments>` beyond the request-id string at index 3.

use Common::Error::Common as Error_Common;
use serde_json::{Value, json};

use crate::ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO;

/// Forwards `<Arguments>` to the registration's sidecar under the explicit
/// `<Method>` name.
///
/// # Errors
///
/// Propagates `Error_Common::Enum::IPCError` from
/// `InvokeProvider::ForwardCancellable`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	registration:&ProviderRegistrationDTO,

	method:&str,

	arguments:Vec<Value>,
) -> Result<Value, Error_Common::Enum> {
	// Extract renderer-supplied requestID from the fourth argument if present.
	let RequestIdentifier = arguments
		.get(3)
		.and_then(|v| v.as_str())
		.filter(|s| !s.is_empty())
		.map(String::from);

	let Cancellations = Environment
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
