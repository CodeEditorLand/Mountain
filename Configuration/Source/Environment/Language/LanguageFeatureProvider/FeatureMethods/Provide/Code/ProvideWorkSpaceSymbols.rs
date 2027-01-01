//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Code::ProvideWorkSpaceSymbols: provides workspace symbols for a query
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <Query>) -> Result<Option<Value>, Error_Common::Enum>`:
//!   scans `LanguageProviders` for the first `WorkspaceSymbol` provider and
//!   invokes `InvokeProvider::Dispatch::Fn::Fn` with `[handle, query]`.
//! - `MUST` record the reply's `cacheId` in the resolve lifecycle and annotate
//!   the reply (`_providerHandle` on the reply object and each symbol) so
//!   `$resolveWorkspaceSymbol`/`$releaseWorkspaceSymbols` can be routed by
//!   provider handle (mechanism: `Resolve::RecordAndAnnotate`).
//! - Refuses a missing registered provider or a `null` reply by returning
//!   `Ok(None)` (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a forward error as `Err(Error_Common::Enum)` (mechanism: `?`).
//!
//! ## Limits
//!
//! - Invokes only the first `WorkspaceSymbol` provider in scan order; does not
//!   aggregate results from multiple providers.
//! - Does not validate the query or the reply; the sidecar JSON value is
//!   returned as-is.

/// Provides workspace symbols for the query through the first registered
/// `WorkspaceSymbol` provider.
///
/// # Errors
///
/// Propagates forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	query: String,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {
	// Workspace symbols have no document URI; pick the first registered
	// WorkspaceSymbol provider from the global registry.
	let MatchingRegistration = {
		let mut Found = None;

		let _ = Environment
			.ApplicationState
			.Extension
			.ProviderRegistration
			.LanguageProviders
			.scan::<u64, ()>(.., |_, Provider| {
				if Provider.ProviderType
					== ProviderType::DTOProviderType::WorkspaceSymbol
				{
					Found = Some(Provider.clone());

					return std::ops::ControlFlow::Break(());
				}

				std::ops::ControlFlow::Continue(())
			});

		Found
	};

	match MatchingRegistration {
		Some(registration) => {
			let response =
				super::super::super::InvokeProvider::Dispatch::Fn::Fn(
					Environment,
					&registration,
					vec![json!(registration.Handle), json!(query)],
				)
				.await?;

			if response.is_null() {
				Ok(None)
			} else {
				Ok(Some(super::super::super::Resolve::RecordAndAnnotate::Fn(
					ProviderType::DTOProviderType::WorkspaceSymbol,
					Some(registration.Handle),
					response,
				)))
			}
		},

		None => Ok(None),
	}
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use serde_json::{Value, json};
