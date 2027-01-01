//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::Reactor::Test::SnapshotReadsReflectWrites: SnapshotReadsReflectWrites

#[test]
fn Fn() {
	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = ProviderRegistration::default();

		let Empty = State.LanguageProviders.Snapshot();

		assert!(Empty.is_empty());

		State.RegisterProvider(10, Provider(10, "rust")).await;

		let First = State.LanguageProviders.Snapshot();

		// A write publishes a new immutable snapshot; the old snapshot keeps
		// its old contents.
		assert!(!std::sync::Arc::ptr_eq(&Empty, &First));

		assert!(Empty.is_empty());

		assert_eq!(First.len(), 1);

		assert_eq!(State.GetProviders().len(), 1);

		assert_eq!(State.GetProvider(10).map(|P| P.Handle), Some(10));

		assert_eq!(
			State
				.GetProvidersForLanguage("rust")
				.into_iter()
				.map(|P| P.Handle)
				.collect::<Vec<_>>(),
			vec![10]
		);

		State.RegisterProvider(20, Provider(20, "python")).await;

		let Second = State.LanguageProviders.Snapshot();

		assert!(!std::sync::Arc::ptr_eq(&First, &Second));

		assert_eq!(First.len(), 1);

		assert_eq!(Second.len(), 2);

		assert_eq!(State.GetProviders().len(), 2);

		// Replacing one handle keeps the other provider and changes the
		// language selector seen by `GetProvidersForLanguage`.
		State.RegisterProvider(10, Provider(10, "typescript")).await;

		let Third = State.LanguageProviders.Snapshot();

		assert!(!std::sync::Arc::ptr_eq(&Second, &Third));

		assert_eq!(Second.len(), 2);

		assert_eq!(Third.len(), 2);

		assert!(State.GetProvidersForLanguage("rust").is_empty());

		assert_eq!(
			State
				.GetProvidersForLanguage("typescript")
				.into_iter()
				.map(|P| P.Handle)
				.collect::<Vec<_>>(),
			vec![10]
		);

		assert_eq!(
			State
				.GetProvidersForLanguage("python")
				.into_iter()
				.map(|P| P.Handle)
				.collect::<Vec<_>>(),
			vec![20]
		);

		// Unregistering publishes a new snapshot as well.
		assert!(State.UnregisterProvider(10).await);

		let Fourth = State.LanguageProviders.Snapshot();

		assert!(!std::sync::Arc::ptr_eq(&Third, &Fourth));

		assert_eq!(Third.len(), 2);

		assert_eq!(Fourth.len(), 1);

		assert!(State.GetProvider(10).is_none());

		assert!(State.GetProvidersForLanguage("typescript").is_empty());
	});
}

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::json;

use crate::ApplicationState::{
	DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	State::ExtensionState::ProviderRegistration::ExtensionStateProviderRegistrationRow as ProviderRegistration,
};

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
