//! # ProviderRegistration::Test::DuplicateHandleIsRefused: the typed broker owns handle uniqueness

#[test]
fn DuplicateHandleFromAnotherOwnerIsRefused() {
	let State = ProviderRegistration::default();

	assert!(State.RegisterProvider(7, Provider(7, "cocoon-main")));

	assert!(!State.RegisterProvider(7, Provider(7, "cocoon-other")));

	assert_eq!(
		State.GetProvider(7).map(|Provider| Provider.SideCarIdentifier),
		Some("cocoon-main".to_string())
	);

	assert!(State.UnregisterProvider(7));

	assert!(State.RegisterProvider(7, Provider(7, "cocoon-other")));
}

#[test]
fn SameOwnerReplacesTheRegistration() {
	let State = ProviderRegistration::default();

	assert!(State.RegisterProvider(3, Provider(3, "cocoon-main")));

	assert!(State.RegisterProvider(3, Provider(3, "cocoon-main")));

	assert_eq!(
		State.GetProvider(3).map(|Provider| Provider.SideCarIdentifier),
		Some("cocoon-main".to_string())
	);
}

fn Provider(Handle: u32, Owner: &str) -> ProviderRegistrationDTO {
	ProviderRegistrationDTO {
		ExtensionIdentifier: json!("ext.one"),

		Handle,

		Options: None,

		ProviderType: ProviderType::DTOProviderType::Hover,

		Selector: json!([{ "language": "rust" }]),

		SideCarIdentifier: Owner.to_string(),
	}
}

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::json;

use crate::ApplicationState::{
	DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	State::ExtensionState::ProviderRegistration::ExtensionStateProviderRegistrationRow as ProviderRegistration,
};
