//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::Reactor::Test::CloneSharing: CloneSharing

#[test]
fn Fn() {

	// Clones are valid outside a runtime and share the same empty snapshot.
	let State = ScannedExtensions::default();

	let Clone = State.clone();

	assert!(std::sync::Arc::ptr_eq(
		&State.ScannedExtensions.Snapshot(),

		&Clone.ScannedExtensions.Snapshot()
	));

	let Handle = State.ScannedExtensions.clone();

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// A write through the original is visible through the clone and the
		// extracted handle, and all three keep sharing one snapshot cell.
		State
			.AddOrUpdate("acme.one".to_string(), Extension("acme.one", "One"))
			.await;

		assert_eq!(
			Clone.Get("acme.one").map(|Extension| Extension.Name),

			Some("One".to_string())
		);

		assert_eq!(
			Handle.read("acme.one", |_, Extension| Extension.Name.clone()),

			Some("One".to_string())
		);

		assert!(std::sync::Arc::ptr_eq(
			&State.ScannedExtensions.Snapshot(),

			&Clone.ScannedExtensions.Snapshot()
		));

		// A write through the clone is visible through the original.
		Clone
			.AddOrUpdate("acme.two".to_string(), Extension("acme.two", "Two"))
			.await;

		assert_eq!(State.Count(), 2);

		assert_eq!(
			State.Get("acme.two").map(|Extension| Extension.Name),

			Some("Two".to_string())
		);

		// A write through the extracted handle is visible through both.
		Handle
			.AddOrUpdate(
				"acme.three".to_string(),

				Extension("acme.three", "Three"),
			)
			.await;

		assert_eq!(State.Count(), 3);

		assert!(Clone.Contains("acme.three"));

		// Removing through the clone is visible through the original.
		Clone.Remove("acme.one").await;

		assert!(!State.Contains("acme.one"));

		assert_eq!(State.Count(), 2);

		// SetAll through the clone replaces the table seen by the original.
		let mut Replacement = BBTreeMap::new();

		Replacement
			.insert("acme.only".to_string(), Extension("acme.only", "Only"));

		Clone.SetAll(Replacement).await;

		assert_eq!(State.Count(), 1);

		assert!(State.Contains("acme.only"));

		assert!(!State.Contains("acme.two"));

		// Dropping the original does not stop the shared actor: the remaining
		// clone keeps writing and reading the same table.
		drop(State);

		Clone
			.AddOrUpdate(
				"acme.four".to_string(),

				Extension("acme.four", "Four"),
			)
			.await;

		assert_eq!(Clone.Count(), 2);

		assert_eq!(
			Handle.read("acme.four", |_, Extension| Extension.Name.clone()),

			Some("Four".to_string())
		);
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

use bbtree::unsync::BBTreeMap;
