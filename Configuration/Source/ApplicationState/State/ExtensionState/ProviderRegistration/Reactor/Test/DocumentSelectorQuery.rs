//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::Reactor::Test::DocumentSelectorQuery: DocumentSelectorQuery

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = ProviderRegistration::default();

		// Filtered provider: only TypeScript files with a `file` scheme.
		State
			.RegisterProvider(
				1,

				Provider(
					1,

					json!([{
						"language": "typescript",
						"pattern": "**/*.ts",
						"scheme": "file"
					}]),
				),
			)
			.await;

		// Language-only provider: matches every document of the language.
		State
			.RegisterProvider(
				2,

				Provider(2, json!([{ "language": "typescript" }])),
			)
			.await;

		// Wildcard language string.
		State.RegisterProvider(3, Provider(3, json!("*"))).await;

		// A matching document gets every applicable provider in handle order.
		assert_eq!(
			Handles(&State.GetProvidersForDocument(
				"file:///work/src/a.ts",

				"typescript"
			)),

			vec![1, 2, 3]
		);

		// Scheme constraint rejects an untitled document for handle 1.
		assert_eq!(
			Handles(
				&State.GetProvidersForDocument(
					"untitled:Untitled-1",

					"typescript"
				)
			),

			vec![2, 3]
		);

		// Pattern constraint rejects a `.tsx` path for handle 1.
		assert_eq!(
			Handles(&State.GetProvidersForDocument(
				"file:///work/src/a.tsx",

				"typescript"
			)),

			vec![2, 3]
		);

		// Language-only convenience query keeps its language-only semantics.
		assert_eq!(
			Handles(&State.GetProvidersForLanguage("typescript")),

			vec![1, 2, 3]
		);

		// Unrelated languages only match the wildcard provider.
		assert_eq!(
			Handles(
				&State.GetProvidersForDocument("file:///work/src/a.rs", "rust")
			),

			vec![3]
		);

		// Unregistering removes the provider from document queries too.
		assert!(State.UnregisterProvider(2).await);

		assert_eq!(
			Handles(&State.GetProvidersForDocument(
				"file:///work/src/a.ts",

				"typescript"
			)),

			vec![1, 3]
		);
	});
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
