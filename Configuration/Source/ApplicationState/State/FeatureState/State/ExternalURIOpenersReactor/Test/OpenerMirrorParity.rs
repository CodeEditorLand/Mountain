//! # LibraryMountain::ApplicationState::State::FeatureState::State::ExternalURIOpenersReactor::Test::OpenerMirrorParity: OpenerMirrorParity

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = FeatureState::default();

		let Openers = &State.ExternalURIOpeners;

		// Insert out of scheme order; the read facade keeps ascending order.
		Openers
			.Insert(
				"https".to_string(),

				Registration("https", "ext.one", "opener-a"),
			)
			.await;

		Openers
			.Insert(
				"http".to_string(),

				Registration("http", "ext.one", "opener-a"),
			)
			.await;

		Openers
			.Insert(
				"mailto".to_string(),

				Registration("mailto", "ext.two", "opener-b"),
			)
			.await;

		assert_eq!(Openers.len(), 3);

		assert!(!Openers.is_empty());

		assert!(Openers.contains_key(&"https".to_string()));

		// `read` mirrors `BBTreeMap::read`, including the key/value closure.
		let Read = Openers
			.read(&"https".to_string(), |_, Entry| Entry.clone())
			.expect("https opener");

		assert_eq!(Read.OpenerID, "opener-a");

		assert_eq!(Read.ExtensionID, "ext.one");

		assert!(Openers.read(&"ftp".to_string(), |_, _| ()).is_none());

		// `scan` walks ascending scheme order until the closure breaks.
		let mut Schemes = Vec::new();

		assert_eq!(
			Openers.scan::<String, ()>(.., |Scheme, _| {
				Schemes.push(Scheme.clone());

				std::ops::ControlFlow::Continue(())
			}),

			None
		);

		assert_eq!(Schemes, vec!["http", "https", "mailto"]);

		// Last registration for a scheme wins.
		Openers
			.Insert(
				"https".to_string(),

				Registration("https", "ext.three", "opener-c"),
			)
			.await;

		assert_eq!(Openers.len(), 3);

		assert_eq!(
			Openers
				.read(&"https".to_string(), |_, Entry| Entry.OpenerID.clone())
				.as_deref(),

			Some("opener-c")
		);

		// Removing by opener id removes every scheme row of that opener only.
		let Removed = Openers.RemoveByOpenerID("opener-a".to_string()).await;

		assert_eq!(Removed, vec!["http"]);

		assert_eq!(Openers.len(), 2);

		assert!(Openers.read(&"http".to_string(), |_, _| ()).is_none());

		// `Remove` returns the stored row and is a no-op when absent.
		let Removed =
			Openers.Remove("mailto".to_string()).await.expect("mailto opener");

		assert_eq!(Removed.OpenerID, "opener-b");

		assert!(Openers.Remove("mailto".to_string()).await.is_none());

		assert_eq!(Openers.len(), 1);

		// `Clear` empties the mirror and reports how many rows were removed.
		assert_eq!(Openers.Clear().await, 1);

		assert!(Openers.is_empty());

		assert_eq!(Openers.Clear().await, 0);
	});
}

use crate::ApplicationState::State::FeatureState::State::{
	ExternalURIOpenerRegistration::StateExternalURIOpenerRegistration as ExternalURIOpenerRegistration,
	FeatureStateStateRow as FeatureState,
};

fn Registration(
	Scheme:&str,

	ExtensionID:&str,

	OpenerID:&str,
) -> ExternalURIOpenerRegistration {

	ExternalURIOpenerRegistration {
		Scheme:Scheme.to_string(),

		ExtensionID:ExtensionID.to_string(),

		OpenerID:OpenerID.to_string(),
	}
}
