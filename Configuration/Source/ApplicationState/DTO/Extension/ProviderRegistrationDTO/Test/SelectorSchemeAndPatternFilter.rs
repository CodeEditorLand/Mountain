//! # LibraryMountain::ApplicationState::DTO::Extension::ProviderRegistrationDTO::Test::SelectorSchemeAndPatternFilter: SelectorSchemeAndPatternFilter

#[test]
fn SelectorSchemeAndPatternFilter() {

	let Registration = DTO(json!([{
		"language": "typescript",
		"pattern": "**/*.ts",
		"scheme": "file"
	}]));

	assert!(
		Registration.MatchesSelector("file:///work/src/a.ts", "typescript")
	);

	assert!(!Registration.MatchesSelector("untitled:Untitled-1", "typescript"));

	assert!(
		!Registration.MatchesSelector("file:///work/src/a.tsx", "typescript")
	);

	// An empty URI skips URI-based constraints so language-only callers
	// still resolve the provider.
	assert!(Registration.MatchesSelector("", "typescript"));
}

use Common::LanguageFeature::DTO::ProviderType;

use serde::{Deserialize, Serialize};

use serde_json::{Value, json};

use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::{
	ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Test::DTO::Fn as DTO,
};
