//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::GetProvidersForDocument: GetProvidersForDocument

impl Struct {

	/// Gets every provider whose selector accepts `DocumentURI` for
	/// `Language`.
	///
	/// Unlike `GetProvidersForLanguage`, which has no document to match
	/// against, this applies the selector's `scheme` and `pattern` constraints
	/// as well as its `language` constraint. Providers are returned in
	/// ascending handle order, matching the `BBTreeMap` scan order of both
	/// storage modes.
	pub fn GetProvidersForDocument(
		&self,

		DocumentURI:&str,

		Language:&str,
	) -> Vec<ProviderRegistrationDTO> {
		let mut Providers = Vec::new();

		let _ = self.LanguageProviders.scan::<u64, ()>(.., |_, Provider| {
			if Provider.MatchesSelector(DocumentURI, Language) {
				Providers.push(Provider.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		Providers
	}
}

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
		State::ExtensionState::ProviderRegistration::Struct,
	},
	dev_log,
};
