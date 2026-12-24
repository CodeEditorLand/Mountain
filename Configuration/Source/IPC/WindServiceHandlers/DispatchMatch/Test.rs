//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Test: dispatch helper tests
//!
	//! Proves a Sky content push reports the stored document's dirty state.

	/// A Sky content push must report the stored document's dirty state.
	///
	/// The event body used to hard-code `isDirty: true`, so a document the
	/// user had undone back to the saved state - and a URI Mountain never
	/// opened - both reached Cocoon as dirty.
	#[test]
	fn content_changed_reports_the_document_dirty_state() {
		assert!(
			!ContentChangedIsDirty(None),
			"an untracked document is not known to be dirty"
		);

		let mut Document = DocumentStateDTO::Create(
			Url::parse("file:///tmp/content-changed.rs").expect("uri"),
			None,
			"let A = 1;\n".to_string(),
		)
		.expect("document");

		assert!(!ContentChangedIsDirty(Some(&Document)), "clean document");

		Document.IsDirty = true;

		assert!(ContentChangedIsDirty(Some(&Document)), "dirty document");
	}

	/// Delta parsing keeps batches ordered and converts Monaco's 1-based
	/// ranges to the 0-based shape DocumentStateDTO expects.
	#[test]
	fn model_change_batches_convert_one_based_ranges() {
		let Change = json!({
			"range": {
				"endColumn": 3,
				"endLineNumber": 2,
				"startColumn": 3,
				"startLineNumber": 2
			},
			"rangeLength": 0,
			"rangeOffset": 8,
			"text": "x"
		});

		let BatchesPayload = json!({
			"batches": [{ "changes": [Change.clone()], "version": 3 }],
			"uri": "file:///tmp/delta.ts",
			"version": 4
		});

		let Batches =
			ParseModelChangeBatches(&BatchesPayload, 4).expect("batches");

		assert_eq!(Batches.len(), 1);

		assert_eq!(Batches[0].0, 3);

		let ZeroBased = ToZeroBasedModelChanges(&Batches[0].1);

		assert_eq!(
			ZeroBased[0]["range"],
			json!({
				"startLineNumber": 1,
				"startColumn": 2,
				"endLineNumber": 1,
				"endColumn": 2
			})
		);

		assert_eq!(ZeroBased[0]["text"], json!("x"));

		// Cocoon receives the original 1-based range.
		assert_eq!(Batches[0].1[0]["range"]["startLineNumber"], json!(2));

		let SinglePayload = json!({
			"changes": [Change],
			"uri": "file:///tmp/delta.ts",
			"version": 9
		});

		let Single =
			ParseModelChangeBatches(&SinglePayload, 9).expect("single batch");

		assert_eq!(Single.len(), 1);

		assert_eq!(Single[0].0, 9);

		// A payload with an empty change list must fall back to full text.
		let Empty = json!({ "changes": [], "uri": "file:///tmp/delta.ts", "version": 5 });

		assert!(ParseModelChangeBatches(&Empty, 5).is_none());
	}

	/// Tab DTOs preserve Sky's `input` descriptor verbatim through
	/// normalization, the mirror and the operation/resync DTOs; a legacy
	/// snapshot without one keeps `uri` only.
	#[test]
	fn tab_snapshot_dto_preserves_input_descriptor() {
		let Input = json!({
			"kind": 2,
			"modified": "file:///tmp/b.ts",
			"original": "file:///tmp/a.ts"
		});

		let Groups = NormalizeSkyTabGroups(&json!({
			"groups": [{
				"id": "g1",
				"isActive": true,
				"tabs": [{
					"id": "g1~diff",
					"input": Input,
					"isActive": true,
					"label": "a.ts <-> b.ts",
					"uri": "file:///tmp/b.ts"
				}],
				"viewColumn": 1
			}]
		}));

		assert_eq!(Groups[0]["tabs"][0]["input"], Input);

		let Tab = TabSnapshotOf(&Groups[0]["tabs"][0]);

		let Dto = TabSnapshotDto(&Tab);

		assert_eq!(Dto["input"], Input);

		let Legacy = TabSnapshotOf(&json!({
			"id": "g1~text",
			"label": "a.ts",
			"uri": "file:///tmp/a.ts"
		}));

		let LegacyDto = TabSnapshotDto(&Legacy);

		assert!(LegacyDto.get("input").is_none());

		assert_eq!(LegacyDto["uri"], json!("file:///tmp/a.ts"));
	}

	use url::Url;

	use serde_json::json;
	use super::{
	Model::{
		ContentChangedIsDirty::Fn as ContentChangedIsDirty,
		ParseModelChangeBatches::Fn as ParseModelChangeBatches,
		ToZeroBasedModelChanges::Fn as ToZeroBasedModelChanges,
	},
	Tab::{
		NormalizeSkyTabGroups::Fn as NormalizeSkyTabGroups,
		TabSnapshotDto::Fn as TabSnapshotDto,
		TabSnapshotOf::Fn as TabSnapshotOf,
	},
};
	use crate::ApplicationState::DTO::Document::DocumentStateDTO::Struct as DocumentStateDTO;
