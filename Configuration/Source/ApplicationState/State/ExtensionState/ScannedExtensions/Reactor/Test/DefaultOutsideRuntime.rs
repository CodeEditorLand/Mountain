//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::Reactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// `default()` must be valid outside a Tokio runtime: the reactor handle
	// starts with an empty snapshot and spawns nothing.
	let State = ScannedExtensions::default();

	assert!(State.GetAll().is_empty());

	assert_eq!(State.Count(), 0);

	assert!(!State.Contains("acme.one"));

	assert!(State.Get("acme.one").is_none());

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// The first async write lazily starts the actor; the snapshot reads
		// below observe the published write.
		State
			.AddOrUpdate("acme.one".to_string(), Extension("acme.one", "One"))
			.await;

		assert_eq!(State.Count(), 1);

		assert!(State.Contains("acme.one"));

		assert_eq!(
			State.Get("acme.one").map(|Extension| Extension.Name),

			Some("One".to_string())
		);

		State.Clear().await;

		assert!(State.GetAll().is_empty());

		assert_eq!(State.Count(), 0);
	});
}

use serde_json::json;

use crate::ApplicationState::{
	DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	State::ExtensionState::ScannedExtensions::ExtensionStateScannedExtensionsRow as ScannedExtensions,
};

fn Extension(Identifier:&str, Name:&str) -> ExtensionDescriptionStateDTO {

	ExtensionDescriptionStateDTO::CreateMinimal(
		json!({ "value": Identifier }),

		Name.to_string(),

		"1.0.0".to_string(),

		"acme".to_string(),
	)
	.expect("minimal extension")
}
