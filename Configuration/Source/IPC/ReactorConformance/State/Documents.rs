//! # LibraryMountain::IPC::ReactorConformance::State::Documents: open-documents reactor checks
//!
//! ## Contract
//!
//! - With `ReactorDocuments`, exercises open-document insert/upsert, removal,
//!   clearing and URI listing through the real `Documents` handle.
//! - Without it, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented semantics; the default non-reactor
//!   path is compiled out under this feature and is not compared in process.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `Documents` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorDocuments")]
	{
		use url::Url;

		use crate::{
			ApplicationState::{
				DTO::Document::DocumentStateDTO::DocumentDocumentStateDTO as DocumentStateDTO,
				State::FeatureState::Editor::Documents::EditorDocuments as Documents,
			},
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Family = "Documents";

		let AddOrUpdate = "Documents::AddOrUpdate";

		let Remove = "Documents::Remove";

		let Clear = "Documents::Clear";

		let GetURIs = "Documents::GetURIs";

		let Document = |Name:&str, Text:&str| {
			DocumentStateDTO::Create(
				Url::parse(&format!("file:///{Name}")).expect("document URI"),

				Some("rust".to_string()),

				Text.to_string(),
			)
			.expect("document DTO")
		};

		Suite::new(
			"State::Documents",

			Family,

			vec![
				Verify("insert-and-upsert", AddOrUpdate, Family, || {
					let State = Documents::default();

					let First = Document("b.rs", "fn b() {}");

					Run(async {
						State
							.AddOrUpdate("file:///b.rs".to_string(), First)
							.await;

						assert_eq!(State.Count(), 1);

						assert!(State.Contains("file:///b.rs"));

						let Stored =
							State.Get("file:///b.rs").expect("stored document");

						assert_eq!(Stored.LanguageIdentifier, "rust");

						assert_eq!(Stored.GetText(), "fn b() {}");

						// Reads hand out detached values: mutating the returned
						// map must not change stored state.
						let mut All = State.GetAll();

						All.get_mut("file:///b.rs")
							.expect("entry")
							.LanguageIdentifier = "changed".to_string();

						assert_eq!(
							State
								.Get("file:///b.rs")
								.expect("stored document")
								.LanguageIdentifier,

							"rust"
						);

						// Upsert replaces the document under the same key.
						State
							.AddOrUpdate(
								"file:///b.rs".to_string(),

								Document("b.rs", "fn b() { 1 }"),
							)
							.await;

						assert_eq!(State.Count(), 1);

						assert_eq!(
							State
								.Get("file:///b.rs")
								.expect("upserted document")
								.GetText(),

							"fn b() { 1 }"
						);
					});
				}),

				Verify("removes-only-target-uri", Remove, Family, || {
					let State = Documents::default();

					Run(async {
						for Name in ["a.rs", "m.rs", "z.rs"] {
							State
								.AddOrUpdate(
									format!("file:///{Name}"),

									Document(Name, "text"),
								)
								.await;
						}

						State.Remove("file:///m.rs").await;

						assert_eq!(State.Count(), 2);

						assert_eq!(
							State.GetURIs(),

							vec![
								"file:///a.rs".to_string(),

								"file:///z.rs".to_string()
							]
						);

						assert!(!State.Contains("file:///m.rs"));

						assert!(!State.GetAll().contains_key("file:///m.rs"));

						State.Remove("file:///absent.rs").await;

						assert_eq!(State.Count(), 2);
					});
				}),

				Verify("clear-empties-registry", Clear, Family, || {
					let State = Documents::default();

					Run(async {
						State
							.AddOrUpdate(
								"file:///a.rs".to_string(),

								Document("a.rs", "a"),
							)
							.await;

						State
							.AddOrUpdate(
								"file:///b.rs".to_string(),

								Document("b.rs", "b"),
							)
							.await;

						State.Clear().await;

						assert_eq!(State.Count(), 0);

						assert!(State.GetAll().is_empty());

						assert!(State.GetURIs().is_empty());

						assert!(!State.Contains("file:///a.rs"));
					});
				}),

				Verify("lists-uris-in-sorted-order", GetURIs, Family, || {
					let State = Documents::default();

					Run(async {
						State
							.AddOrUpdate(
								"file:///z.rs".to_string(),

								Document("z.rs", "z"),
							)
							.await;

						State
							.AddOrUpdate(
								"file:///a.rs".to_string(),

								Document("a.rs", "a"),
							)
							.await;

						assert_eq!(
							State.GetURIs(),

							vec![
								"file:///a.rs".to_string(),

								"file:///z.rs".to_string()
							]
						);

						assert_eq!(State.Count(), State.GetURIs().len());
					});
				}),
			],
		)
	}

	#[cfg(not(feature = "ReactorDocuments"))]
	{
		Unsupported("State::Documents", "Documents", "ReactorDocuments")
	}
}
