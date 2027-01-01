//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::ApplyOutcome: ApplyOutcome

/// The outcome of applying a set of changes to a document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentStateDTOApplyOutcome {

	/// The changes were newer than the stored version and have been applied.
	Applied,

	/// The changes were at or behind the stored version and were ignored.
	Stale,
}

pub mod ShouldNotify;

use Common::{Error::Common as Error_Common, Utility::URLSerializationHelper};

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::{
	ApplicationState::{
		DTO::Document::{
			RPCModelContentChangeDTO::DocumentRPCModelContentChangeDTORowType as RPCModelContentChangeDTO,
			RPCRangeDTO::DocumentRPCRangeDTORowType as RPCRangeDTO,
		},
		Internal::TextProcessing::Fn as AnalyzeTextLinesAndEOL,
	},
	dev_log,
};
