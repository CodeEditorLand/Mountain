//! # Mountain::Environment::LanguageFeatureProvider::FeatureMethods::ProvideWorkSpaceSymbols
//!
//! ## What this is
//!
//! Provides workspace symbols for a query string: workspace-symbol providers
//! are registered globally (no document URI), so the first registered
//! `WorkspaceSymbol` provider is invoked with `[handle, query]`.
//!
//! ## What it refuses
//!
//! - No registered provider or a null response: returns `Ok(None)`.

use CommonLibrary::{Error::Common, LanguageFeature::DTO::ProviderType};
use serde_json::{Value, json};

pub(crate) async fn Fn(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	query:String,
) -> Result<Option<Value>, Common::Enum> {
	// Workspace symbols don't have a specific document URI - use a dummy
	// lookup. The provider is registered globally, so we pick the first
	// WorkspaceSymbol provider.
	let MatchingRegistration = {
		let mut Found = None;

		let _ = environment
			.ApplicationState
			.Extension
			.ProviderRegistration
			.LanguageProviders
			.scan::<u32, ()>(.., |_, Provider| {
				if Provider.ProviderType == ProviderType::Enum::WorkspaceSymbol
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
			let response = super::InvokeProvider::Fn(
				environment,
				&registration,
				vec![json!(registration.Handle), json!(query)],
			)
			.await?;

			if response.is_null() { Ok(None) } else { Ok(Some(response)) }
		},

		None => Ok(None),
	}
}
