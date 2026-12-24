//! # LibraryMountain::ApplicationState::DTO::Extension::ProviderRegistrationDTO::Test::SelectorLanguageShapesMatch: SelectorLanguageShapesMatch

use Common::LanguageFeature::DTO::ProviderType;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use serde_json::json;
use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO;
use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::Test::Dto::Fn as Dto;

#[test]
fn SelectorLanguageShapesMatch() {
	assert!(
		Dto(json!([{ "language": "typescript" }]))
			.MatchesSelector("file:///a.ts", "typescript")
	);

	assert!(
		!Dto(json!([{ "language": "typescript" }]))
			.MatchesSelector("file:///a.rs", "rust")
	);

	assert!(
		Dto(json!([{ "language": ["rust", "go"] }]))
			.MatchesSelector("file:///a.rs", "rust")
	);

	assert!(
		Dto(json!([{ "language": "*" }]))
			.MatchesSelector("untitled:Untitled-1", "plaintext")
	);

	assert!(Dto(json!("rust")).MatchesSelector("file:///a.rs", "rust"));

	assert!(
		Dto(json!({ "language": ["rust"] }))
			.MatchesSelector("file:///a.rs", "rust")
	);
}
