//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::Reactor::Test::SnapshotReadsReflectWrites: SnapshotReadsReflectWrites

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = ScannedExtensions::default();

		let Empty = State.ScannedExtensions.Snapshot();

		assert!(Empty.is_empty());

		State
			.AddOrUpdate("acme.b".to_string(), Extension("acme.b", "Bee"))
			.await;

		State
			.AddOrUpdate("acme.a".to_string(), Extension("acme.a", "Aye"))
			.await;

		let First = State.ScannedExtensions.Snapshot();

		// A write publishes a new immutable snapshot; the old snapshot keeps
		// its old contents.
		assert!(!std::sync::Arc::ptr_eq(&Empty, &First));

		assert!(Empty.is_empty());

		assert_eq!(First.len(), 2);

		assert_eq!(State.Count(), 2);

		assert!(State.Contains("acme.a"));

		assert!(State.Contains("acme.b"));

		assert_eq!(
			State.Get("acme.a").map(|Extension| Extension.Name),

			Some("Aye".to_string())
		);

		assert_eq!(
			State.Get("acme.b").map(|Extension| Extension.Name),

			Some("Bee".to_string())
		);

		// Updating an existing identifier replaces the description and
		// publishes a new snapshot without changing the key count.
		State
			.AddOrUpdate("acme.a".to_string(), Extension("acme.a", "Updated"))
			.await;

		let Second = State.ScannedExtensions.Snapshot();

		assert!(!std::sync::Arc::ptr_eq(&First, &Second));

		assert_eq!(First.len(), 2);

		assert_eq!(
			First.get("acme.a").map(|Extension| Extension.Name.clone()),

			Some("Aye".to_string())
		);

		assert_eq!(Second.len(), 2);

		assert_eq!(
			State.Get("acme.a").map(|Extension| Extension.Name),

			Some("Updated".to_string())
		);

		// Removal publishes a new snapshot; the previous snapshot is intact.
		State.Remove("acme.b").await;

		let Third = State.ScannedExtensions.Snapshot();

		assert!(!std::sync::Arc::ptr_eq(&Second, &Third));

		assert_eq!(Second.len(), 2);

		assert_eq!(Third.len(), 1);

		assert!(!State.Contains("acme.b"));

		assert_eq!(State.Count(), 1);

		// `SetAll` publishes the replacement snapshot.
		let mut Replacement = BBTreeMap::new();

		Replacement.insert("acme.c".to_string(), Extension("acme.c", "Sea"));

		State.SetAll(Replacement).await;

		let Fourth = State.ScannedExtensions.Snapshot();

		assert!(!std::sync::Arc::ptr_eq(&Third, &Fourth));

		assert_eq!(Third.len(), 1);

		assert_eq!(Fourth.len(), 1);

		assert!(!State.Contains("acme.a"));

		assert!(State.Contains("acme.c"));

		assert_eq!(
			State.Get("acme.c").map(|Extension| Extension.Name),

			Some("Sea".to_string())
		);

		// `Clear` publishes the empty snapshot.
		State.Clear().await;

		let Fifth = State.ScannedExtensions.Snapshot();

		assert!(!std::sync::Arc::ptr_eq(&Fourth, &Fifth));

		assert_eq!(Fourth.len(), 1);

		assert!(Fifth.is_empty());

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

use bbtree::unsync::BBTreeMap;
