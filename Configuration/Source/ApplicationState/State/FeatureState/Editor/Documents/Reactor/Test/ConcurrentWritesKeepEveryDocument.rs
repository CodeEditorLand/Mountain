//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::Reactor::Test::ConcurrentWritesKeepEveryDocument: ConcurrentWritesKeepEveryDocument

#[test]
fn Fn() {

	// Concurrent first writes race the lazy actor start as well as each
	// other's snapshot publications.
	let State = Documents::default();

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let mut Tasks = Vec::new();

		for Index in 0..32 {
			let State = State.clone();

			Tasks.push(tokio::spawn(async move {
				let URI = format!("file:///doc{Index}.rs");

				let Document = DocumentStateDTO::Create(
					Url::parse(&URI).expect("uri"),

					Some("rust".to_string()),

					format!("fn doc{Index}() {{}}"),
				)
				.expect("document");

				State.AddOrUpdate(URI, Document).await;
			}));
		}

		for Task in Tasks {
			Task.await.expect("writer task");
		}

		assert_eq!(State.Count(), 32);

		for Index in 0..32 {
			let URI = format!("file:///doc{Index}.rs");

			assert!(State.Contains(&URI));

			assert_eq!(
				State.Get(&URI).expect("document").GetText(),

				format!("fn doc{Index}() {{}}")
			);
		}

		// Concurrent read-modify-write updates on one URI are serialized by
		// the handle's write gate, so no increment is lost.
		let CounterURI = "file:///counter.rs".to_string();

		State
			.AddOrUpdate(
				CounterURI.clone(),

				DocumentStateDTO::Create(
					Url::parse(&CounterURI).expect("uri"),

					Some("rust".to_string()),

					"counter".to_string(),
				)
				.expect("document"),
			)
			.await;

		let mut Updates = Vec::new();

		for _ in 0..32 {
			let State = State.clone();

			let URI = CounterURI.clone();

			Updates.push(tokio::spawn(async move {
				State
					.OpenDocuments
					.update(&URI, |_, Document| {
						Document.Version += 1;
					})
					.await
					.expect("existing document");
			}));
		}

		for Task in Updates {
			Task.await.expect("updater task");
		}

		assert_eq!(State.Get(&CounterURI).expect("counter").Version, 33);

		assert_eq!(State.Count(), 33);
	});
}

use url::Url;

use crate::ApplicationState::{
	DTO::Document::DocumentStateDTO::DocumentDocumentStateDTO as DocumentStateDTO,
	State::FeatureState::Editor::Documents::EditorDocuments as Documents,
};
