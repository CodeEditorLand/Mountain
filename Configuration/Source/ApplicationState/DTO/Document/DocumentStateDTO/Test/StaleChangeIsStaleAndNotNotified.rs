//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::Test::StaleChangeIsStaleAndNotNotified: stale_change_is_stale_and_not_notified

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

	let Outcome =
		Document.ApplyChanges(Document.Version, &json!("gamma"), true).unwrap();

	assert_eq!(Outcome, ApplyOutcome::Stale);

	assert!(!Outcome.ShouldNotify());

	assert_eq!(Document.GetText(), "alpha\nbeta");

	assert_eq!(Document.Version, 1);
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
