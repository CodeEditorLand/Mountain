//! # LibraryMountain::ApplicationState::DTO::Extension::ProviderRegistrationDTO::Test::DTO: DTO

pub(crate) fn Fn(Selector:serde_json::Value) -> ProviderRegistrationDTO {

	ProviderRegistrationDTO::New(
		1,

		ProviderType::DTOProviderType::Hover,

		Selector,

		"cocoon-main".to_string(),

		json!("test.extension"),
	)
	.expect("sidecar identifier within limit")
}

use Common::LanguageFeature::DTO::ProviderType;

use serde::{Deserialize, Serialize};

use serde_json::{Value, json};

use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO;
