//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::Reactor::Test::CountContainsURIsParity: CountContainsURIsParity

#[test]
fn Fn() {

	let State = Documents::default();

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let URIs = ["file:///z.rs", "file:///a.rs", "file:///m.rs"];

		for &URI in &URIs {
			let Document = DocumentStateDTO::Create(
				Url::parse(URI).expect("uri"),

				Some("rust".to_string()),

				format!("content of {URI}"),
			)
			.expect("document");

			State.AddOrUpdate(URI.to_string(), Document).await;
		}

		assert_eq!(State.Count(), 3);

		// `GetURIs` preserves the map's key ordering.
		assert_eq!(
			State.GetURIs(),

			vec![
				"file:///a.rs".to_string(),

				"file:///m.rs".to_string(),

				"file:///z.rs".to_string(),
			]
		);

		let All = State.GetAll();

		assert_eq!(All.len(), 3);

		for &URI in &URIs {
			assert!(State.Contains(URI));

			assert!(All.contains_key(URI));

			assert_eq!(
				State.Get(URI).expect("document").GetText(),

				format!("content of {URI}")
			);
		}

		assert!(!State.Contains("file:///missing.rs"));

		// Replacing an existing key preserves count and URI order.
		let Replacement = DocumentStateDTO::Create(
			Url::parse("file:///m.rs").expect("uri"),

			Some("rust".to_string()),

			"replaced".to_string(),
		)
		.expect("document");

		State.AddOrUpdate("file:///m.rs".to_string(), Replacement).await;

		assert_eq!(State.Count(), 3);

		assert_eq!(
			State.GetURIs(),

			vec![
				"file:///a.rs".to_string(),

				"file:///m.rs".to_string(),

				"file:///z.rs".to_string(),
			]
		);

		assert_eq!(
			State.Get("file:///m.rs").expect("document").GetText(),

			"replaced"
		);

		State.Remove("file:///m.rs").await;

		assert_eq!(State.Count(), 2);

		assert_eq!(
			State.GetURIs(),

			vec!["file:///a.rs".to_string(), "file:///z.rs".to_string()]
		);

		assert!(!State.Contains("file:///m.rs"));

		assert!(!State.GetAll().contains_key("file:///m.rs"));
	});
}

use url::Url;

use crate::ApplicationState::{
	DTO::Document::DocumentStateDTO::DocumentDocumentStateDTO as DocumentStateDTO,
	State::FeatureState::Editor::Documents::EditorDocuments as Documents,
};
