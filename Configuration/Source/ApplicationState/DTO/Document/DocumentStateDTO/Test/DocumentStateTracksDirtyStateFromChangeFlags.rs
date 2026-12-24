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
use Common::Error::Common as Error_Common;
use Common::Utility::URLSerializationHelper;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use url::Url;
use crate::ApplicationState::Internal::TextProcessing::Fn as AnalyzeTextLinesAndEOL;
use crate::dev_log;
use crate::ApplicationState::DTO::Document::RPCModelContentChangeDTO::Struct as RPCModelContentChangeDTO;
use crate::ApplicationState::DTO::Document::RPCRangeDTO::Struct as RPCRangeDTO;
use serde_json::json;
use crate::ApplicationState::DTO::Document::DocumentStateDTO::Struct as DocumentStateDTO;
use crate::ApplicationState::DTO::Document::DocumentStateDTO::ApplyOutcome::Enum as ApplyOutcome;
