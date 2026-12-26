//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::Test::DocumentStateTracksDirtyStateFromChangeFlags: document_state_tracks_dirty_state_from_change_flags

/// The dirty flag arrives with the change and must survive the DTO: a
/// clean edit reports clean, and an undo back to the saved state reports
/// clean again.
#[test]
fn document_state_tracks_dirty_state_from_change_flags() {

	let mut Document = DocumentStateDTO::Create(
		Url::parse("file:///test/dirty.txt").unwrap(),

		None,

		"alpha".to_string(),
	)
	.unwrap();

	assert!(!Document.IsDirty);

	assert_eq!(
		Document.ApplyChanges(2, &json!("alpha"), false).unwrap(),

		ApplyOutcome::Applied
	);

	assert!(!Document.IsDirty);

	assert_eq!(
		Document.ApplyChanges(3, &json!("alpha beta"), true).unwrap(),

		ApplyOutcome::Applied
	);

	assert!(Document.IsDirty);

	assert_eq!(
		Document.ApplyChanges(4, &json!("alpha"), false).unwrap(),

		ApplyOutcome::Applied
	);

	assert!(!Document.IsDirty);
}

use bbtree::unsync::BBTreeMap;

use Common::{Error::Common as Error_Common, Utility::URLSerializationHelper};

use serde::{Deserialize, Serialize};

use serde_json::{Value, json};

use url::Url;

use crate::{
	ApplicationState::{
		DTO::Document::{
			DocumentStateDTO::{
				ApplyOutcome::Enum as ApplyOutcome,
				Struct as DocumentStateDTO,
			},
			RPCModelContentChangeDTO::Struct as RPCModelContentChangeDTO,
			RPCRangeDTO::Struct as RPCRangeDTO,
		},
		Internal::TextProcessing::Fn as AnalyzeTextLinesAndEOL,
	},
	dev_log,
};
