//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::Reactor::Test::CrudParity: CrudParity

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = ProviderRegistration::default();

		// Register out of handle order; reads stay in ascending handle order
		// like the default `BBTreeMap`.
		State.RegisterProvider(9, Provider(9, "rust")).await;

		State.RegisterProvider(3, Provider(3, "typescript")).await;

		State.RegisterProvider(7, Provider(7, "rust")).await;

		let All = State.GetProviders();

		assert_eq!(All.len(), 3);

		for Handle in [3u32, 7, 9] {
			assert_eq!(All.get(&Handle).map(|P| P.Handle), Some(Handle));
		}

		assert_eq!(State.GetProvider(3).map(|P| P.Handle), Some(3));

		assert!(State.GetProvider(4).is_none());

		// `GetProvidersForLanguage` preserves ascending scan order.
		assert_eq!(
			State
				.GetProvidersForLanguage("rust")
				.into_iter()
				.map(|P| P.Handle)
				.collect::<Vec<_>>(),

			vec![7, 9]
		);

		assert_eq!(
			State
				.GetProvidersForLanguage("typescript")
				.into_iter()
				.map(|P| P.Handle)
				.collect::<Vec<_>>(),

			vec![3]
		);

		assert!(State.GetProvidersForLanguage("go").is_empty());

		// `range_cloned` yields handles in ascending order.
		let Keys:Vec<u64> = State
			.LanguageProviders
			.range_cloned::<u64, _>(..)
			.map(|(Handle, _)| Handle)
			.collect();

		assert_eq!(Keys, vec![3, 7, 9]);

		// Replacement overwrites the handle in place (no duplicate key).
		State.RegisterProvider(7, Provider(7, "go")).await;

		let Replaced = State.GetProvider(7).expect("replaced provider");

		assert_eq!(Replaced.Handle, 7);

		assert_eq!(Replaced.Selector, json!([{ "language": "go" }]));

		assert_eq!(State.GetProviders().len(), 3);

		assert_eq!(
			State
				.GetProvidersForLanguage("rust")
				.into_iter()
				.map(|P| P.Handle)
				.collect::<Vec<_>>(),

			vec![9]
		);

		assert_eq!(
			State
				.GetProvidersForLanguage("go")
				.into_iter()
				.map(|P| P.Handle)
				.collect::<Vec<_>>(),

			vec![7]
		);

		// Unregistering an absent handle reports `false` and changes nothing.
		assert!(!State.UnregisterProvider(404).await);

		assert_eq!(State.GetProviders().len(), 3);

		// Unregistering a present handle removes it; a second unregister
		// reports `false`.
		assert!(State.UnregisterProvider(9).await);

		assert!(State.GetProvider(9).is_none());

		assert_eq!(State.GetProviders().len(), 2);

		assert!(!State.UnregisterProvider(9).await);

		// Read facade parity with `BBTreeMap`.
		assert!(State.LanguageProviders.contains_key(&7u64));

		assert!(!State.LanguageProviders.contains_key(&9u64));

		assert!(!State.LanguageProviders.is_empty());

		assert_eq!(State.LanguageProviders.len(), 2);

		assert_eq!(
			State
				.LanguageProviders
				.read(&3u64, |Key, Provider| { (*Key, Provider.Handle) }),

			Some((3, 3))
		);

		assert_eq!(
			State
				.LanguageProviders
				.read(&404u64, |_, Provider| Provider.Handle),

			None
		);

		let mut Scanned = Vec::new();

		assert_eq!(
			State.LanguageProviders.scan::<u64, u32>(.., |Handle, _| {
				Scanned.push(*Handle);

				if *Handle == 7 {
					return std::ops::ControlFlow::Break(7);
				}

				std::ops::ControlFlow::Continue(())
			}),

			Some(7)
		);

		assert_eq!(Scanned, vec![3, 7]);

		let mut Counted = 0usize;

		assert_eq!(
			State.LanguageProviders.scan::<u64, ()>(.., |_, _| {
				Counted += 1;

				std::ops::ControlFlow::Continue(())
			}),

			None
		);

		assert_eq!(Counted, 2);

		// Remove the remaining entries so the table is empty again.
		assert!(State.UnregisterProvider(3).await);

		assert!(State.UnregisterProvider(7).await);

		assert!(State.GetProviders().is_empty());

		assert!(State.LanguageProviders.is_empty());
	});
}

use Common::LanguageFeature::DTO::ProviderType;

use serde_json::json;

use crate::ApplicationState::{
	DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	State::ExtensionState::ProviderRegistration::ExtensionStateProviderRegistrationRow as ProviderRegistration,
};

fn Provider(Handle:u32, Language:&str) -> ProviderRegistrationDTO {

	ProviderRegistrationDTO {
		ExtensionIdentifier:json!("ext.one"),

		Handle,

		Options:None,

		ProviderType:ProviderType::DTOProviderType::Hover,

		Selector:json!([{ "language": Language }]),

		SideCarIdentifier:"cocoon-main".to_string(),
	}
}
