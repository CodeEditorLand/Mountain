//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::Reactor::Test::SnapshotReadsReflectWrites: SnapshotReadsReflectWrites

#[test]
fn Fn() {

	// `default()` must be valid outside a Tokio runtime: the handle starts
	// with an empty-map snapshot and spawns nothing.
	let State = Documents::default();

	assert_eq!(State.Count(), 0);

	assert!(State.GetAll().is_empty());

	assert!(State.GetURIs().is_empty());

	assert!(!State.Contains("file:///b.rs"));

	assert!(State.Get("file:///b.rs").is_none());

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let First = DocumentStateDTO::Create(
			Url::parse("file:///b.rs").expect("uri"),

			Some("rust".to_string()),

			"fn b() {}".to_string(),
		)
		.expect("document");

		State.AddOrUpdate("file:///b.rs".to_string(), First.clone()).await;

		let Stored = State.Get("file:///b.rs").expect("stored document");

		assert_eq!(Stored.URI.as_str(), "file:///b.rs");

		assert_eq!(Stored.LanguageIdentifier, "rust");

		assert_eq!(Stored.GetText(), "fn b() {}");

		assert!(State.Contains("file:///b.rs"));

		assert_eq!(State.Count(), 1);

		// Getters clone out of the snapshot: mutating the returned map or DTO
		// must not change the stored document.
		let mut All = State.GetAll();

		assert_eq!(All.len(), 1);

		All.get_mut("file:///b.rs").expect("entry").LanguageIdentifier =
			"changed".to_string();

		assert_eq!(
			State
				.Get("file:///b.rs")
				.expect("stored document")
				.LanguageIdentifier,

			"rust"
		);

		// AddOrUpdate replaces the stored document for an existing key.
		let mut Updated = First.clone();

		Updated.Version = 2;

		Updated.Lines = vec!["fn b() { 2 }".to_string()];

		State.AddOrUpdate("file:///b.rs".to_string(), Updated).await;

		let Replaced = State.Get("file:///b.rs").expect("replaced document");

		assert_eq!(Replaced.Version, 2);

		assert_eq!(Replaced.GetText(), "fn b() { 2 }");

		assert_eq!(State.Count(), 1);

		// Handle `update` mutates through the reactor and returns the closure
		// result; a missing URI returns `None` without invoking the closure.
		let Version = State
			.OpenDocuments
			.update("file:///b.rs", |_, Document| {
				Document.Version += 1;

				Document.Version
			})
			.await;

		assert_eq!(Version, Some(3));

		assert_eq!(
			State.Get("file:///b.rs").expect("updated document").Version,

			3
		);

		assert_eq!(
			State.OpenDocuments.update("file:///missing.rs", |_, _| 1).await,

			None
		);

		assert_eq!(State.Count(), 1);

		// Handle `remove` returns the removed document and publishes the
		// removal before replying.
		let Removed = State.OpenDocuments.remove("file:///b.rs").await;

		assert_eq!(Removed.expect("removed document").Version, 3);

		assert!(!State.Contains("file:///b.rs"));

		assert!(State.Get("file:///b.rs").is_none());

		assert_eq!(State.Count(), 0);

		assert!(State.GetAll().is_empty());

		assert!(State.GetURIs().is_empty());

		// Removing an absent URI is a no-op.
		State.Remove("file:///absent.rs").await;

		assert_eq!(State.Count(), 0);

		State
			.AddOrUpdate(
				"file:///a.rs".to_string(),

				DocumentStateDTO::Create(
					Url::parse("file:///a.rs").expect("uri"),

					Some("rust".to_string()),

					"fn a() {}".to_string(),
				)
				.expect("document"),
			)
			.await;

		State
			.AddOrUpdate(
				"file:///c.rs".to_string(),

				DocumentStateDTO::Create(
					Url::parse("file:///c.rs").expect("uri"),

					Some("rust".to_string()),

					"fn c() {}".to_string(),
				)
				.expect("document"),
			)
			.await;

		assert_eq!(State.Count(), 2);

		State.Clear().await;

		assert_eq!(State.Count(), 0);

		assert!(State.GetAll().is_empty());

		assert!(State.GetURIs().is_empty());

		assert!(!State.Contains("file:///a.rs"));

		assert!(!State.Contains("file:///c.rs"));
	});
}

use url::Url;

use crate::ApplicationState::{
	DTO::Document::DocumentStateDTO::DocumentDocumentStateDTO as DocumentStateDTO,
	State::FeatureState::Editor::Documents::EditorDocuments as Documents,
};
