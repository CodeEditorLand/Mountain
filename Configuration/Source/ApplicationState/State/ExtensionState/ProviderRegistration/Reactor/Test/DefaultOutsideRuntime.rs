//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::Reactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {
	// `default()` must be valid outside a Tokio runtime: the reactor handle
	// starts with an empty snapshot and spawns nothing.
	let State = ProviderRegistration::default();

	assert!(State.GetProviders().is_empty());

	assert!(State.GetProvider(1).is_none());

	assert!(State.GetProvidersForLanguage("rust").is_empty());

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// The first async write lazily starts the actor; the snapshot read
		// below observes the published write.
		State.RegisterProvider(7, Provider(7, "rust")).await;

		assert_eq!(State.GetProvider(7).map(|P| P.Handle), Some(7));

		assert_eq!(State.GetProviders().len(), 1);

		assert!(State.UnregisterProvider(7).await);

		assert!(State.GetProvider(7).is_none());

		assert!(State.GetProviders().is_empty());
	});
}

fn Provider(Handle: u32, Language: &str) -> ProviderRegistrationDTO {
	ProviderRegistrationDTO {
		ExtensionIdentifier: json!("ext.one"),

		Handle,

		Options: None,

		ProviderType: ProviderType::DTOProviderType::Hover,

		Selector: json!([{ "language": Language }]),

		SideCarIdentifier: "cocoon-main".to_string(),
	}
}

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::json;

use crate::ApplicationState::{
	DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	State::ExtensionState::ProviderRegistration::ExtensionStateProviderRegistrationRow as ProviderRegistration,
};
