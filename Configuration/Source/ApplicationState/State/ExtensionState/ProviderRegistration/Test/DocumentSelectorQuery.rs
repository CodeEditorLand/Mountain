//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::Test::DocumentSelectorQuery: DocumentSelectorQuery

#[test]
fn Fn() {

	let State = ProviderRegistration::default();

	State.RegisterProvider(
		1,

		Provider(
			1,

			json!([{
				"language": "typescript",
				"pattern": "**/*.ts",
				"scheme": "file"
			}]),
		),
	);

	State.RegisterProvider(
		2,

		Provider(2, json!([{ "language": "typescript" }])),
	);

	State.RegisterProvider(3, Provider(3, json!("*")));

	assert_eq!(
		Handles(
			&State
				.GetProvidersForDocument("file:///work/src/a.ts", "typescript")
		),

		vec![1, 2, 3]
	);

	assert_eq!(
		Handles(
			&State.GetProvidersForDocument("untitled:Untitled-1", "typescript")
		),

		vec![2, 3]
	);

	assert_eq!(
		Handles(
			&State.GetProvidersForDocument(
				"file:///work/src/a.tsx",

				"typescript"
			)
		),

		vec![2, 3]
	);

	assert_eq!(
		Handles(&State.GetProvidersForLanguage("typescript")),

		vec![1, 2, 3]
	);

	assert_eq!(
		Handles(
			&State.GetProvidersForDocument("file:///work/src/a.rs", "rust")
		),

		vec![3]
	);
}

use Common::LanguageFeature::DTO::ProviderType;

use serde_json::{Value, json};

use crate::ApplicationState::{
	DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	State::ExtensionState::ProviderRegistration::ExtensionStateProviderRegistrationRow as ProviderRegistration,
};

fn Provider(Handle:u32, Selector:Value) -> ProviderRegistrationDTO {

	ProviderRegistrationDTO {
		ExtensionIdentifier:json!("ext.one"),

		Handle,

		Options:None,

		ProviderType:ProviderType::DTOProviderType::Hover,

		Selector,

		SideCarIdentifier:"cocoon-main".to_string(),
	}
}

fn Handles(Providers:&[ProviderRegistrationDTO]) -> Vec<u32> {

	Providers.iter().map(|Provider| Provider.Handle).collect()
}
