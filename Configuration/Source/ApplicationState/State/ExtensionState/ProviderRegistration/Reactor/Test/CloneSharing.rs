//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::Reactor::Test::CloneSharing: CloneSharing

#[test]
fn Fn() {
	// Clones are valid outside a runtime and share the same empty snapshot.
	let State = ProviderRegistration::default();

	let Clone = State.clone();

	assert!(std::sync::Arc::ptr_eq(
		&State.LanguageProviders.Snapshot(),
		&Clone.LanguageProviders.Snapshot()
	));

	let Handle = State.LanguageProviders.clone();

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// A write through the original is visible through the clone and the
		// extracted handle, and all three keep sharing one snapshot cell.
		State.RegisterProvider(1, Provider(1, "rust")).await;

		assert_eq!(Clone.GetProvider(1).map(|P| P.Handle), Some(1));

		assert_eq!(Handle.read(&1u64, |_, P| P.Handle), Some(1));

		assert!(std::sync::Arc::ptr_eq(
			&State.LanguageProviders.Snapshot(),
			&Clone.LanguageProviders.Snapshot()
		));

		// A write through the clone is visible through the original.
		Clone.RegisterProvider(2, Provider(2, "python")).await;

		assert_eq!(State.GetProvider(2).map(|P| P.Handle), Some(2));

		assert_eq!(State.GetProviders().len(), 2);

		// A write through the extracted handle is visible through both.
		Handle.RegisterProvider(3, Provider(3, "go")).await;

		assert_eq!(State.GetProviders().len(), 3);

		assert!(Clone.GetProvider(3).is_some());

		// Removing through the clone is visible through the original.
		assert!(Clone.UnregisterProvider(1).await);

		assert!(State.GetProvider(1).is_none());

		assert_eq!(State.GetProviders().len(), 2);

		// Dropping the original does not stop the shared actor: the remaining
		// clone keeps writing and reading the same table.
		drop(State);

		Clone.RegisterProvider(4, Provider(4, "json")).await;

		assert_eq!(Clone.GetProvider(4).map(|P| P.Handle), Some(4));

		assert_eq!(Handle.read(&4u64, |_, P| P.Handle), Some(4));

		assert_eq!(Clone.GetProviders().len(), 3);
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
