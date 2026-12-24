//! # LibraryMountain::ApplicationState::DTO::Extension::ProviderRegistrationDTO::Test::Dto: Dto

use Common::LanguageFeature::DTO::ProviderType;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use serde_json::json;
use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO;

pub(super) fn Fn(Selector:serde_json::Value) -> ProviderRegistrationDTO {
	ProviderRegistrationDTO::New(
		1,
		ProviderType::Enum::Hover,
		Selector,
		"cocoon-main".to_string(),
		json!("test.extension"),
	)
	.expect("sidecar identifier within limit")
}
