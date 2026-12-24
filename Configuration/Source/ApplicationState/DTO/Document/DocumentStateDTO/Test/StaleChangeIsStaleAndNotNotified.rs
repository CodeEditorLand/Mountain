//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::Test::StaleChangeIsStaleAndNotNotified: stale_change_is_stale_and_not_notified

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

/// A change at or behind the stored version is `Stale`, leaves the
/// document untouched, and must not be forwarded to Cocoon.
#[test]
fn stale_change_is_stale_and_not_notified() {
	let mut Document = DocumentStateDTO::Create(
		Url::parse("file:///test/stale.txt").unwrap(),
		None,
		"alpha\nbeta".to_string(),
	)
	.unwrap();

	let Outcome = Document
		.ApplyChanges(Document.Version, &json!("gamma"), true)
		.unwrap();

	assert_eq!(Outcome, ApplyOutcome::Stale);

	assert!(!Outcome.ShouldNotify());

	assert_eq!(Document.GetText(), "alpha\nbeta");

	assert_eq!(Document.Version, 1);
}
