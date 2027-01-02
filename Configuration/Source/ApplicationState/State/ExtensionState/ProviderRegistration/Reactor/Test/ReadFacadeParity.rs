//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::Reactor::Test::ReadFacadeParity: ReadFacadeParity

#[test]
fn Fn() {
	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = ProviderRegistration::default();

		State.RegisterProvider(5, Provider(5, "go")).await;

		State.RegisterProvider(1, Provider(1, "rust")).await;

		State.RegisterProvider(9, Provider(9, "python")).await;

		let Handle = &State.LanguageProviders;

		// `scan` over the full range visits ascending handles.
		let mut Scanned = Vec::new();

		assert_eq!(
			Handle.scan::<u64, ()>(.., |Key, Provider| {
				Scanned.push((*Key, Provider.Handle));

				std::ops::ControlFlow::Continue(())
			}),
			None
		);

		assert_eq!(Scanned, vec![(1, 1), (5, 5), (9, 9)]);

		// `scan` honours range bounds and stops on `Break`.
		let mut Partial = Vec::new();

		assert_eq!(
			Handle.scan::<u64, u64>(5u64.., |Key, _| {
				Partial.push(*Key);

				if *Key == 9 {
					return std::ops::ControlFlow::Break(9);
				}

				std::ops::ControlFlow::Continue(())
			}),
			Some(9)
		);

		assert_eq!(Partial, vec![5, 9]);

		// `range_cloned` honours range bounds, keeps ascending order and hands
		// out detached clones.
		let Keys: Vec<u64> =
			Handle.range_cloned::<u64, _>(5u64..).map(|(Key, _)| Key).collect();

		assert_eq!(Keys, vec![5, 9]);

		let Detached: Vec<(u64, ProviderRegistrationDTO)> =
			Handle.range_cloned::<u64, _>(..).collect();

		assert_eq!(Detached.len(), 3);

		let mut Mutated = Detached[1].1.clone();

		Mutated.Selector = serde_json::Value::Null;

		assert_eq!(
			State.GetProvider(5).map(|P| P.Selector),
			Some(json!([{ "language": "go" }]))
		);

		// `read` and `contains_key` behave like `BBTreeMap`.
		assert_eq!(
			Handle.read(&5u64, |Stored, Provider| (*Stored, Provider.Handle)),
			Some((5, 5))
		);

		assert_eq!(Handle.read(&404u64, |_, Provider| Provider.Handle), None);

		assert!(Handle.contains_key(&1u64));

		assert!(!Handle.contains_key(&404u64));

		assert!(!Handle.is_empty());

		assert_eq!(Handle.len(), 3);

		// `Read` exposes the whole immutable snapshot map directly.
		let Direct =
			Handle.Read(|Map| Map.keys().copied().collect::<Vec<u64>>());

		assert_eq!(Direct, vec![1, 5, 9]);

		assert!(std::sync::Arc::ptr_eq(
			&Handle.Snapshot(),
			&State.LanguageProviders.Snapshot()
		));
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
