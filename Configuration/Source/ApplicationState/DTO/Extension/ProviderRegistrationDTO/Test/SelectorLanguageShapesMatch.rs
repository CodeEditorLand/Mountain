//! # LibraryMountain::ApplicationState::DTO::Extension::ProviderRegistrationDTO::Test::SelectorLanguageShapesMatch: SelectorLanguageShapesMatch

#[test]
fn SelectorLanguageShapesMatch() {

	assert!(
		DTO(json!([{ "language": "typescript" }]))
			.MatchesSelector("file:///a.ts", "typescript")
	);

	assert!(
		!DTO(json!([{ "language": "typescript" }]))
			.MatchesSelector("file:///a.rs", "rust")
	);

	assert!(
		DTO(json!([{ "language": ["rust", "go"] }]))
			.MatchesSelector("file:///a.rs", "rust")
	);

	assert!(
		DTO(json!([{ "language": "*" }]))
			.MatchesSelector("untitled:Untitled-1", "plaintext")
	);

	assert!(DTO(json!("rust")).MatchesSelector("file:///a.rs", "rust"));

	assert!(
		DTO(json!({ "language": ["rust"] }))
			.MatchesSelector("file:///a.rs", "rust")
	);
}

use Common::LanguageFeature::DTO::ProviderType;

use serde::{Deserialize, Serialize};

use serde_json::{Value, json};

use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::{
	ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Test::DTO::Fn as DTO,
};
