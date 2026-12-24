//! # LibraryMountain::ApplicationState::DTO::Extension::ProviderRegistrationDTO::Test::SelectorSchemeAndPatternFilter: SelectorSchemeAndPatternFilter

#[test]
fn SelectorSchemeAndPatternFilter() {
	let Registration = Dto(json!([{
		"language": "typescript",
		"pattern": "**/*.ts",
		"scheme": "file"
	}]));

	assert!(
		Registration.MatchesSelector("file:///work/src/a.ts", "typescript")
	);

	assert!(
		!Registration.MatchesSelector("untitled:Untitled-1", "typescript")
	);

	assert!(
		!Registration
			.MatchesSelector("file:///work/src/a.tsx", "typescript")
	);

	// An empty URI skips URI-based constraints so language-only callers
	// still resolve the provider.
	assert!(Registration.MatchesSelector("", "typescript"));
}

use Common::LanguageFeature::DTO::ProviderType;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use serde_json::json;
use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO;
use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::Test::Dto::Fn as Dto;
