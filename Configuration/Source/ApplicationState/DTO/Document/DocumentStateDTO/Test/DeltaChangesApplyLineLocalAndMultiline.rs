//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::Test::DeltaChangesApplyLineLocalAndMultiline: delta_changes_apply_line_local_and_multiline

/// Single-line deltas take the line-local path and multi-line deltas the
/// join/re-split path; both must produce the same expected lines.
#[test]
fn delta_changes_apply_line_local_and_multiline() {

	let mut Document = DocumentStateDTO::Create(
		Url::parse("file:///test/delta.txt").unwrap(),

		None,

		"alpha\nbeta\ngamma".to_string(),
	)
	.unwrap();

	assert_eq!(
		Document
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

				true
			)
			.unwrap(),

		ApplyOutcome::Applied
	);

	assert_eq!(Document.Lines, vec!["alpha", "BETA", "gamma"]);

	assert_eq!(
		Document
			.ApplyChanges(
				3,

				&json!([{
					"range": {
						"endColumn": 4,
						"endLineNumber": 1,
						"startColumn": 5,
						"startLineNumber": 0
					},
					"text": "\nX"
				}]),

				true
			)
			.unwrap(),

		ApplyOutcome::Applied
	);

	assert_eq!(Document.Lines, vec!["alpha", "X", "gamma"]);
}

use Common::{Error::Common as Error_Common, Utility::URLSerializationHelper};

use serde::{Deserialize, Serialize};

use serde_json::{Value, json};

use url::Url;

use crate::{
	ApplicationState::{
		DTO::Document::{
			DocumentStateDTO::{
				ApplyOutcome::DocumentStateDTOApplyOutcome as ApplyOutcome,
				DocumentDocumentStateDTO as DocumentStateDTO,
			},
			RPCModelContentChangeDTO::DocumentRPCModelContentChangeDTORowType as RPCModelContentChangeDTO,
			RPCRangeDTO::DocumentRPCRangeDTORowType as RPCRangeDTO,
		},
		Internal::TextProcessing::Fn as AnalyzeTextLinesAndEOL,
	},
	dev_log,
};
