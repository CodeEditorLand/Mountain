//! # LibraryMountain::IPC::ReactorConformance::VSCode::Documents: VS Code open-document registry and text-model oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::Documents`.
//! - With `ReactorDocuments`, exercises the real `Documents` open-document
//!   registry and the `DocumentStateDTO` text-document methods against
//!   expectations taken from
//!   `Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/
//!   extHostDocumentsAndEditors.ts` (document map keyed by resource,
//!   `getDocument`/`allDocuments`, add/remove), `workbench/api/common/
//!   extHostDocumentData.ts` (`version`, `isDirty`, `eol` getters),
//!   `workbench/api/test/browser/extHostDocumentsAndEditors.test.ts` (document
//!   add/remove delta), `workbench/api/test/browser/
//!   extHostDocumentData.test.ts` (line mapping after replace/insert/EOL
//!   change), `editor/test/common/model/textModel.test.ts`
//!   (`TextModelData.fromString` one-line and multiline EOL/lines),
//!   `editor/common/model/textModel.ts` (initial version id, version
//!   increments, `setEOL`) and `editor/test/common/model/
//!   editableTextModel.test.ts` (version id never goes backwards), cited per
//!   check.
//! - Without `ReactorDocuments`, the suite holds one `Unsupported` check naming
//!   the missing feature.
//!
//! ## Limits
//!
//! - Mountain's `ApplyChanges` takes a full-text string or 0-based RPC delta
//!   ranges (`RPCRangeDTO`), whereas VS Code edits are 1-based `Range`s. The
//!   delta checks use single-line and single-newline edits whose 0-based ranges
//!   are the direct translation of VS Code's `applyEdits` ranges.
//! - `AnalyzeTextLinesAndEOL` follows the vendored `textModel.test.ts:110-125`
//!   mixed-EOL expectation: it counts CR, LF and CRLF endings, selects CRLF
//!   when more than half of the endings are CR-based and normalises every
//!   ending to the selected EOL. The mixed-EOL check is encoded below.
//! - VS Code's `ExtHostDocumentsAndEditors` raises add/remove events and
//!   reference-counts documents per resource. Mountain's registry stores one
//!   document per URI and has no events; reference counting and change events
//!   are outside this suite.
//! - Stale-version rejection is Mountain's guard for out-of-order RPC changes;
//!   VS Code's guarantee that a content change advances the version id is cited
//!   from `textModel.ts` and `editableTextModel.test.ts`.
//! - Each check uses a fresh `Documents::default()` or `DocumentStateDTO` and
//!   its own document URIs, so no state leaks between checks.

use Reactor::Conformance::{Check, Suite};

/// Builds the `VSCode::Documents` behavioural suite.
pub fn Fn() -> Suite {

	let Family = "VSCode::Documents";

	#[cfg(feature = "ReactorDocuments")]
	{
		use serde_json::json;

		use url::Url;

		use crate::{
			ApplicationState::{
				DTO::Document::DocumentStateDTO::{
					ApplyOutcome::DocumentStateDTOApplyOutcome as ApplyOutcome,
					DocumentDocumentStateDTO as DocumentStateDTO,
				},
				State::FeatureState::Editor::Documents::EditorDocuments as DocumentsState,
			},
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Registry = "VSCode::Documents::Registry";

		let TextModel = "VSCode::Documents::TextModel";

		let mut Checks:Vec<Check> = Vec::new();

		let Open = |URI:&str, Language:&str| -> DocumentStateDTO {
			DocumentStateDTO::Create(
				Url::parse(URI).expect("document URL"),

				Some(Language.to_string()),

				"first\nsecond".to_string(),
			)
			.expect("create document")
		};

		let Model = |URI:&str, Content:&str| -> DocumentStateDTO {
			DocumentStateDTO::Create(
				Url::parse(URI).expect("document URL"),

				Some("plaintext".to_string()),

				Content.to_string(),
			)
			.expect("create text model")
		};

		// Oracle: extHostDocumentsAndEditors.ts:41 (`_documents` is a
		// resource-keyed map), :167-173 (`getDocument` returns undefined for an
		// absent resource and `allDocuments` iterates the map) and :71-73
		// (removal deletes the resource entry). A fresh registry therefore has
		// no documents, no URIs and no entry for a missing URI.
		Checks.push(Verify(
			"empty-registry-has-no-documents",

			Registry,

			Family,

			|| {
				let State = DocumentsState::default();

				assert_eq!(State.Count(), 0);

				assert!(State.GetAll().is_empty());

				assert!(State.GetURIs().is_empty());

				assert!(!State.Contains("file:///testbed/file.txt"));

				assert!(State.Get("file:///testbed/file.txt").is_none());
			},
		));

		// Oracle: extHostDocumentsAndEditors.ts:82-104 (opening a document
		// stores it under its resource URI), :167-173 (`getDocument` and
		// `allDocuments` read that map), and
		// extHostDocumentsAndEditors.test.ts:23-38 (an added document carries
		// its URI, language id, version id, lines and EOL).
		Checks.push(Verify(
			"open-documents-are-keyed-by-uri",

			Registry,

			Family,

			|| {
				let State = DocumentsState::default();

				let Resource_A = "file:///testbed/alpha.txt";

				let Resource_B = "file:///testbed/beta.txt";

				Run(async {
					State
						.AddOrUpdate(
							Resource_A.to_string(),

							Open(Resource_A, "plaintext"),
						)
						.await;

					State
						.AddOrUpdate(
							Resource_B.to_string(),

							Open(Resource_B, "rust"),
						)
						.await;

					assert_eq!(State.Count(), 2);

					assert!(State.Contains(Resource_A));

					assert!(State.Contains(Resource_B));

					assert!(!State.Contains("file:///testbed/missing.txt"));

					let Stored =
						State.Get(Resource_A).expect("stored document");

					assert_eq!(Stored.URI.as_str(), Resource_A);

					assert_eq!(Stored.LanguageIdentifier, "plaintext");

					assert_eq!(Stored.Version, 1);

					assert_eq!(Stored.Lines, vec!["first", "second"]);

					assert_eq!(Stored.GetText(), "first\nsecond");

					let Other = State.Get(Resource_B).expect("stored document");

					assert_eq!(Other.URI.as_str(), Resource_B);

					assert_eq!(Other.LanguageIdentifier, "rust");

					assert!(State.Get("file:///testbed/missing.txt").is_none());

					let All = State.GetAll();

					assert_eq!(All.len(), 2);

					assert!(All.contains_key(Resource_A));

					assert!(All.contains_key(Resource_B));

					let mut URIs = State.GetURIs();

					URIs.sort();

					let mut Expected =
						vec![Resource_A.to_string(), Resource_B.to_string()];

					Expected.sort();

					assert_eq!(URIs, Expected);
				});
			},
		));

		// Oracle: extHostDocumentsAndEditors.ts:71-73 (removing a document
		// deletes only that resource entry), :167-173 (the remaining documents
		// stay readable) and extHostDocumentsAndEditors.test.ts:23-61 (a
		// removed document is closed while the registry itself stays usable).
		// Removing an unknown URI is a no-op; clearing closes every document.
		Checks.push(Verify(
			"closing-documents-keeps-registry-consistent",

			Registry,

			Family,

			|| {
				let State = DocumentsState::default();

				let Resource_A = "file:///testbed/close-alpha.txt";

				let Resource_B = "file:///testbed/close-beta.txt";

				let Resource_C = "file:///testbed/close-gamma.txt";

				Run(async {
					for Resource in [Resource_A, Resource_B, Resource_C] {
						State
							.AddOrUpdate(
								Resource.to_string(),

								Open(Resource, "plaintext"),
							)
							.await;
					}

					State.Remove(Resource_B).await;

					assert_eq!(State.Count(), 2);

					assert!(!State.Contains(Resource_B));

					assert!(State.Get(Resource_B).is_none());

					assert!(State.Contains(Resource_A));

					assert!(State.Contains(Resource_C));

					let URIs = State.GetURIs();

					assert_eq!(URIs.len(), 2);

					assert!(!URIs.contains(&Resource_B.to_string()));

					// Removing an unknown URI is a no-op.
					State.Remove("file:///testbed/close-missing.txt").await;

					assert_eq!(State.Count(), 2);

					State.Clear().await;

					assert_eq!(State.Count(), 0);

					assert!(State.GetAll().is_empty());

					assert!(State.GetURIs().is_empty());

					assert!(!State.Contains(Resource_A));

					assert!(!State.Contains(Resource_C));

					assert!(State.Get(Resource_A).is_none());

					// The registry remains usable after clearing.
					State
						.AddOrUpdate(
							Resource_A.to_string(),

							Open(Resource_A, "rust"),
						)
						.await;

					assert_eq!(State.Count(), 1);

					assert_eq!(
						State
							.Get(Resource_A)
							.map(|Document| Document.LanguageIdentifier),

						Some("rust".to_string())
					);
				});
			},
		));

		// Oracle: extHostDocumentsAndEditors.ts:82-104 (the resource map holds
		// one document per URI; re-accepting the same URI replaces that
		// document's data), extHostDocumentData.ts:74 (`version` is read from
		// the model's `_versionId`) and textModel.ts:783 (a content change
		// increments the version id). Re-opening the same URI with a newer
		// version therefore keeps one entry carrying the newer state.
		Checks.push(Verify(
			"replacing-document-updates-same-uri",

			Registry,

			Family,

			|| {
				let State = DocumentsState::default();

				let Resource = "file:///testbed/replaced.txt";

				Run(async {
					State
						.AddOrUpdate(
							Resource.to_string(),

							Open(Resource, "plaintext"),
						)
						.await;

					assert_eq!(State.Count(), 1);

					assert_eq!(
						State.Get(Resource).map(|Document| Document.Version),

						Some(1)
					);

					let mut Updated = Open(Resource, "rust");

					assert_eq!(
						Updated
							.ApplyChanges(2, &json!("updated"), true)
							.expect("apply update"),

						ApplyOutcome::Applied
					);

					State.AddOrUpdate(Resource.to_string(), Updated).await;

					assert_eq!(State.Count(), 1);

					let Stored =
						State.Get(Resource).expect("replaced document");

					assert_eq!(Stored.Version, 2);

					assert_eq!(Stored.LanguageIdentifier, "rust");

					assert_eq!(Stored.GetText(), "updated");

					assert!(Stored.IsDirty);

					assert_eq!(State.GetURIs(), vec![Resource.to_string()]);
				});
			},
		));

		// Oracle: textModel.test.ts:97-108 (`one line text`: EOL '\n', lines
		// ['Hello world!']), :110-125 (`multiline text`: CRLF buffer reports
		// EOL '\r\n' and the split lines), textModel.ts:370 (the model starts
		// at version id 1), extHostDocumentData.ts:42-59 (initial document data
		// carries lines, EOL, version id, not dirty, utf8 encoding) and
		// :74-81 (`version`, `isDirty`, `eol` getters). `GetText` joins the
		// stored lines with the detected EOL, round-tripping the content.
		Checks.push(Verify(
			"create-splits-lines-and-detects-eol",

			TextModel,

			Family,

			|| {
				let OneLine =
					Model("file:///testbed/one-line.txt", "Hello world!");

				assert_eq!(OneLine.EOL, "\n");

				assert_eq!(OneLine.Lines, vec!["Hello world!"]);

				assert_eq!(OneLine.GetText(), "Hello world!");

				assert_eq!(OneLine.Version, 1);

				assert_eq!(OneLine.VersionIdentifier, 1);

				assert!(!OneLine.IsDirty);

				assert!(!OneLine.IsReadonly);

				assert_eq!(OneLine.Encoding, "utf8");

				assert_eq!(OneLine.LanguageIdentifier, "plaintext");

				let Crlf =
					Model("file:///testbed/crlf.txt", "Hello,\r\ndear friend");

				assert_eq!(Crlf.EOL, "\r\n");

				assert_eq!(Crlf.Lines, vec!["Hello,", "dear friend"]);

				assert_eq!(Crlf.GetText(), "Hello,\r\ndear friend");

				let Lf = Model("file:///testbed/lf.txt", "alpha\nbeta\ngamma");

				assert_eq!(Lf.EOL, "\n");

				assert_eq!(Lf.Lines, vec!["alpha", "beta", "gamma"]);

				assert_eq!(Lf.GetText(), "alpha\nbeta\ngamma");
			},
		));

		// Oracle: extHostDocumentData.test.ts:473-480 (`after replace`: a
		// single-line range is replaced with new text while the surrounding
		// lines keep their positions), :482-489 (`after insert line`: a change
		// text containing a newline inserts a line), textModel.ts:783 (each
		// applied content change advances the version id) and
		// extHostDocumentData.ts:102-104 (`_acceptIsDirty` stores the dirty
		// flag reported with the change). The 0-based RPC range (line 1,
		// columns 0..4) is VS Code's 1-based range on line 2, columns 1..5.
		Checks.push(Verify(
			"delta-changes-update-lines-version-and-dirty",

			TextModel,

			Family,

			|| {
				let mut Document =
					Model("file:///testbed/delta.txt", "alpha\nbeta\ngamma");

				let Outcome = Document
					.ApplyChanges(
						2,

						&json!([{
							"range": {
								"endColumn": 4,
								"endLineNumber": 1,
								"startColumn": 0,
								"startLineNumber": 1
							},
							"text": "BETA"
						}]),

						true,
					)
					.expect("apply replace");

				assert_eq!(Outcome, ApplyOutcome::Applied);

				assert!(Outcome.ShouldNotify());

				assert_eq!(Document.Lines, vec!["alpha", "BETA", "gamma"]);

				assert_eq!(Document.GetText(), "alpha\nBETA\ngamma");

				assert_eq!(Document.Version, 2);

				assert_eq!(Document.VersionIdentifier, 2);

				assert!(Document.IsDirty);

				assert_eq!(
					Document
						.ApplyChanges(
							3,

							&json!([{
								"range": {
									"endColumn": 5,
									"endLineNumber": 0,
									"startColumn": 5,
									"startLineNumber": 0
								},
								"text": "\ninserted"
							}]),

							true,
						)
						.expect("apply insert line"),

					ApplyOutcome::Applied
				);

				assert_eq!(
					Document.Lines,

					vec!["alpha", "inserted", "BETA", "gamma"]
				);

				assert_eq!(Document.GetText(), "alpha\ninserted\nBETA\ngamma");

				assert_eq!(Document.EOL, "\n");

				assert_eq!(Document.Version, 3);

				assert_eq!(Document.VersionIdentifier, 3);

				assert!(Document.IsDirty);
			},
		));

		// Oracle: extHostDocumentData.test.ts:527-552 (`after replacing entire
		// content` and `after changing EOL to CRLF`/`LF`: a whole-document
		// change replaces the text and may change the EOL),
		// textModel.ts:547-561 (`setEOL` updates the buffer EOL) and
		// extHostDocumentData.ts:102-104 (the dirty flag follows the change's
		// reported value, so an undo back to the saved state reports clean). A
		// full-text string change updates the lines, EOL, text, version and
		// dirty flag.
		Checks.push(Verify(
			"full-text-change-updates-eol-and-dirty",

			TextModel,

			Family,

			|| {
				let mut Document =
					Model("file:///testbed/full-text.txt", "alpha\nbeta");

				let Outcome = Document
					.ApplyChanges(2, &json!("one\r\ntwo"), false)
					.expect("apply full text");

				assert_eq!(Outcome, ApplyOutcome::Applied);

				assert!(Outcome.ShouldNotify());

				assert_eq!(Document.Lines, vec!["one", "two"]);

				assert_eq!(Document.EOL, "\r\n");

				assert_eq!(Document.GetText(), "one\r\ntwo");

				assert_eq!(Document.Version, 2);

				assert_eq!(Document.VersionIdentifier, 2);

				assert!(!Document.IsDirty);

				assert_eq!(
					Document
						.ApplyChanges(3, &json!("one\ntwo"), true)
						.expect("apply LF full text"),

					ApplyOutcome::Applied
				);

				assert_eq!(Document.EOL, "\n");

				assert_eq!(Document.Lines, vec!["one", "two"]);

				assert_eq!(Document.GetText(), "one\ntwo");

				assert!(Document.IsDirty);

				assert_eq!(Document.Version, 3);
			},
		));

		// Oracle: textModel.ts:783-784 (every content change advances the
		// version id) and editableTextModel.test.ts:1056-1062 (a mirror model
		// warns when the model version id did not advance between edits), with
		// extHostDocumentData.ts:74 exposing that version as
		// `document.version`. A change that does not advance the version is
		// stale: it is not applied, leaves lines, EOL, version and dirty state
		// untouched, and reports that no change notification should be
		// forwarded.
		Checks.push(Verify(
			"stale-version-change-is-ignored",

			TextModel,

			Family,

			|| {
				let mut Document =
					Model("file:///testbed/stale.txt", "alpha\nbeta");

				let Outcome = Document
					.ApplyChanges(1, &json!("gamma"), true)
					.expect("same version");

				assert_eq!(Outcome, ApplyOutcome::Stale);

				assert!(!Outcome.ShouldNotify());

				assert_eq!(Document.GetText(), "alpha\nbeta");

				assert_eq!(Document.Version, 1);

				assert_eq!(Document.VersionIdentifier, 1);

				assert!(!Document.IsDirty);

				let Outcome = Document
					.ApplyChanges(0, &json!("gamma"), true)
					.expect("older version");

				assert_eq!(Outcome, ApplyOutcome::Stale);

				assert!(!Outcome.ShouldNotify());

				assert_eq!(Document.GetText(), "alpha\nbeta");

				assert_eq!(Document.Version, 1);

				assert_eq!(Document.VersionIdentifier, 1);

				assert!(!Document.IsDirty);
			},
		));

		// Oracle: textModel.test.ts:110-125 (`TextModelData.fromString` on
		// `'Hello,\r\ndear friend\nHow\rare\r\nyou?'` selects CRLF because
		// three of the five endings are CR-based and normalises every line
		// ending) and pieceTreeTextBufferBuilder.ts:27-56 (majority EOL choice
		// plus normalisation). An LF-majority mixed input selects LF; the
		// trailing ending yields a trailing empty line.
		Checks.push(Verify(
			"mixed-eol-normalises-to-majority",

			TextModel,

			Family,

			|| {
				let CrMajority = Model(
					"file:///testbed/mixed-crlf.txt",

					"Hello,\r\ndear friend\nHow\rare\r\nyou?",
				);

				assert_eq!(CrMajority.EOL, "\r\n");

				assert_eq!(
					CrMajority.Lines,

					vec!["Hello,", "dear friend", "How", "are", "you?"]
				);

				assert_eq!(
					CrMajority.GetText(),

					"Hello,\r\ndear friend\r\nHow\r\nare\r\nyou?"
				);

				let LfMajority = Model(
					"file:///testbed/mixed-lf.txt",

					"a\r\nb\nc\nd\n",
				);

				assert_eq!(LfMajority.EOL, "\n");

				assert_eq!(LfMajority.Lines, vec!["a", "b", "c", "d", ""]);

				assert_eq!(LfMajority.GetText(), "a\nb\nc\nd\n");

				let NoEnding = Model(
					"file:///testbed/single-line.txt",

					"single line",
				);

				assert_eq!(NoEnding.EOL, "\n");

				assert_eq!(NoEnding.Lines, vec!["single line"]);
			},
		));

		// Descriptor coverage: every model:*/textFile:* IPC/handler row and the
		// Model Service row are attributed to Model with the Mountain
		// owner/native implementation; the capability query projects
		// canonical Container<SurfaceKind> rows and their Link<Owns> ownership edges.
		Checks.push(Verify(
			"descriptor-capability-coverage",

			"VSCode::Documents::Descriptor",

			Family,

			|| {
				let Rows =
					crate::Surface::Projection::Capability::Rows("Model");

				assert!(!Rows.is_empty());

				assert!(Rows.iter().any(|Row| {
					Row.Body.Family == "Service" && Row.Body.Member == "Model"
				}));

				assert!(Rows.iter().any(|Row| {
					Row.Body.Shape == "IPC" && Row.Body.Member == "model:open"
				}));

				assert!(Rows.iter().any(|Row| {
					Row.Body.Shape == "IPC" && Row.Body.Member == "textFile:read"
				}));

				for Row in &Rows {
					if Row.Body.Shape == "IPC" || Row.Body.Shape == "Handler" {
						assert_eq!(Row.Body.Capability, "Model");

						assert_eq!(Row.Body.Owner, "Mountain");

						assert_eq!(Row.Body.Tier, "Mountain");

						assert_eq!(
							Row.Body.Implementation,

							Common::Surface::State::Implementation::Enum::Native
						);

						assert!(
							Row.Body.State
								>= Common::Surface::State::Lifecycle::Enum::Implemented
						);
					}
				}

				let Count =
					crate::Surface::Projection::Capability::Validate("Model")
						.expect("capability rows validate");

				assert_eq!(Count, Rows.len());

				let Graph =
					crate::Surface::Projection::Capability::Graph("Model");

				assert_eq!(
					Graph
						.Containers
						.iter()
						.filter(|Each| matches!(
							Each,

							Common::Notice::ContainerRef::Resolved(_, TypeTag)
								if TypeTag.as_str() == "SurfaceDescriptor"
						))
						.count(),

					Rows.len()
				);

				assert!(!Graph.Links.is_empty());

				Graph.Validate().expect("capability container graph validates");

				assert!(Graph.Is_Acyclic());

				assert_eq!(
					crate::Surface::Projection::Capability::Instances("Model")
						.len(),

					Rows.len()
				);

				let _ =
					crate::Surface::Projection::Capability::Measurement("Model");
			},
		));

		Suite::new("VSCode::Documents", Family, Checks)
	}

	#[cfg(not(feature = "ReactorDocuments"))]
	{
		Suite::new(
			"VSCode::Documents",

			Family,

			vec![Check::Unsupported(
				"VSCode::Documents::Registry/feature-off",

				"VSCode::Documents::Registry",

				Family,

				"ReactorDocuments not compiled: no open-document reactor is available to exercise",
			)],
		)
	}
}
