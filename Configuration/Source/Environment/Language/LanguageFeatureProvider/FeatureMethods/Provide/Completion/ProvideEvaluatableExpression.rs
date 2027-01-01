//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Completion::ProvideEvaluatableExpression: provides the evaluatable expression at a position
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <Position>) -> Result<Option<Value>,
//!   Error_Common::Enum>`: finds the matching `EvaluatableExpression` provider
//!   and invokes `InvokeProvider::Dispatch::Fn::Fn` with `[handle, tagged URI,
//!   position]`.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the expression or reply; the sidecar JSON value is
//!   returned as-is.
//! - Does not distinguish an absent provider from a `null` reply.

/// Provides the evaluatable expression for the given position through the
/// matching `EvaluatableExpression` provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::DTOPosition,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {

	super::super::super::super::Forward::Request::Fn(
		Environment,

		ProviderType::DTOProviderType::EvaluatableExpression,

		&document_uri,

		vec![
			json!({ "external": document_uri.to_string(), "$mid": 1 }),

			super::super::super::super::Wire::Position::Fn(&position_dto),
		],
	)
	.await
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Position, ProviderType},
};

use serde_json::{Value, json};

use url::Url;
