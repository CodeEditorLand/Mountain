//! # LibraryMountain::ApplicationState::State::FeatureState::State::ExternalURIOpenersReactor::Test::HelperMethodsParity: HelperMethodsParity

#[test]
fn Fn() {
	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = FeatureState::default();

		State
			.InsertExternalURIOpener(
				"https".to_string(),
				Registration("https", "ext.one", "opener-a"),
			)
			.await;

		State
			.InsertExternalURIOpener(
				"http".to_string(),
				Registration("http", "ext.one", "opener-a"),
			)
			.await;

		State
			.InsertExternalURIOpener(
				"mailto".to_string(),
				Registration("mailto", "ext.two", "opener-b"),
			)
			.await;

		// The additive helper writes through the reactor and the read facade
		// sees the published snapshot immediately.
		assert_eq!(
			State.ExternalURIOpeners.read(&"https".to_string(), |_, Entry| {
				Entry.OpenerID.clone()
			}),
			Some("opener-a".to_string())
		);

		// Unregistering one opener id drops only its scheme rows.
		State.RemoveExternalURIOpenersByOpenerID("opener-a").await;

		assert_eq!(State.ExternalURIOpeners.len(), 1);

		assert!(
			State
				.ExternalURIOpeners
				.read(&"http".to_string(), |_, _| ())
				.is_none()
		);

		assert!(
			State
				.ExternalURIOpeners
				.read(&"mailto".to_string(), |_, _| ())
				.is_some()
		);

		// Clearing drops every remaining row.
		State.ClearExternalURIOpeners().await;

		assert!(State.ExternalURIOpeners.is_empty());
	});
}

fn Registration(
	Scheme: &str,

	ExtensionID: &str,

	OpenerID: &str,
) -> ExternalURIOpenerRegistration {
	ExternalURIOpenerRegistration {
		Scheme: Scheme.to_string(),

		ExtensionID: ExtensionID.to_string(),

		OpenerID: OpenerID.to_string(),
	}
}

use crate::ApplicationState::State::FeatureState::State::{
	ExternalURIOpenerRegistration::StateExternalURIOpenerRegistration as ExternalURIOpenerRegistration,
	FeatureStateStateRow as FeatureState,
};
