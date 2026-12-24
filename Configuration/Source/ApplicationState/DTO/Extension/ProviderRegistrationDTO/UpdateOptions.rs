//! # LibraryMountain::ApplicationState::DTO::Extension::ProviderRegistrationDTO::UpdateOptions: UpdateOptions

use Common::LanguageFeature::DTO::ProviderType;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct;

impl Struct {
	/// Updates the provider options.
	pub fn UpdateOptions(&mut self, Options:Value) {
		self.Options = Some(Options);
	}
}
