//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::Reactor::Test::ConcurrentUpdates: ConcurrentUpdates

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(4)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// All writers race the very first write, so they race both the lazy
		// actor start and each other's updates.
		let State = ProviderRegistration::default();

		let mut Tasks = Vec::new();

		for Index in 0..32u32 {
			let State = State.clone();

			Tasks.push(tokio::spawn(async move {
				let Handle = Index + 1;

				State
					.RegisterProvider(
						Handle,

						Provider(Handle, &format!("lang-{Index}")),
					)
					.await;

				// The reply is sent after the snapshot is published, so the
				// writer immediately observes its own registration.
				assert_eq!(
					State.GetProvider(Handle).map(|P| P.Handle),

					Some(Handle)
				);
			}));
		}

		for Task in Tasks {
			Task.await.expect("writer task");
		}

		let All = State.GetProviders();

		assert_eq!(All.len(), 32);

		for Index in 0..32u32 {
			let Handle = Index + 1;

			assert_eq!(
				All.get(&Handle).map(|P| P.Selector.clone()),

				Some(json!([{ "language": format!("lang-{Index}") }])),

				"missing provider {Handle}"
			);
		}

		// Concurrent unregisters: only the even-indexed handles are removed.
		let mut Removals = Vec::new();

		for Index in 0..32u32 {
			if Index % 2 == 0 {
				let State = State.clone();

				Removals.push(tokio::spawn(async move {
					assert!(State.UnregisterProvider((Index + 1)).await);
				}));
			}
		}

		for Task in Removals {
			Task.await.expect("remover task");
		}

		assert_eq!(State.GetProviders().len(), 16);

		for Index in 0..32u32 {
			let Handle = Index + 1;

			assert_eq!(
				State.GetProvider(Handle).is_some(),

				Index % 2 == 1,

				"unexpected presence for provider {Handle}"
			);
		}

		// Concurrent writes to one handle are serialized by the actor: the
		// final value is one complete registration, never a torn mix.
		let mut Replacements = Vec::new();

		for Index in 0..16u32 {
			let State = State.clone();

			Replacements.push(tokio::spawn(async move {
				State
					.RegisterProvider(
						100,

						Provider(100, &format!("shared-{Index}")),
					)
					.await;
			}));
		}

		for Task in Replacements {
			Task.await.expect("replacement task");
		}

		let Final = State.GetProvider(100).expect("shared provider");

		assert_eq!(Final.Handle, 100);

		let Selector = Final.Selector.as_array().expect("selector array");

		let Language = Selector[0]
			.get("language")
			.and_then(Value::as_str)
			.expect("selector language");

		assert!(
			(0..16).any(|Index| Language == format!("shared-{Index}").as_str()),

			"unexpected shared language {Language}"
		);

		// Concurrent unregisters of the same handle: exactly one reports that
		// it removed the provider.
		let mut Contended = Vec::new();

		for _ in 0..8 {
			let State = State.clone();

			Contended.push(tokio::spawn(async move {
				State.UnregisterProvider(100).await
			}));
		}

		let mut ReportedTrue = 0usize;

		for Task in Contended {
			if Task.await.expect("contended remover task") {
				ReportedTrue += 1;
			}
		}

		assert_eq!(ReportedTrue, 1);

		assert!(State.GetProvider(100).is_none());
	});
}

use Common::LanguageFeature::DTO::ProviderType;

use serde_json::{Value, json};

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
