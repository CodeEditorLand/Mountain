//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::ApplyOutcome::ShouldNotify: ShouldNotify

impl DocumentStateDTOApplyOutcome {

	/// Whether a change with this outcome should be forwarded to Cocoon.
	/// A stale change carries no new content, so nothing is sent.
	pub fn ShouldNotify(&self) -> bool { matches!(self, Self::Applied) }
}

use Common::{Error::Common as Error_Common, Utility::URLSerializationHelper};

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::{
	ApplicationState::{
		DTO::Document::{
			DocumentStateDTO::ApplyOutcome::DocumentStateDTOApplyOutcome,
			RPCModelContentChangeDTO::DocumentRPCModelContentChangeDTORowType as RPCModelContentChangeDTO,
			RPCRangeDTO::DocumentRPCRangeDTORowType as RPCRangeDTO,
		},
		Internal::TextProcessing::Fn as AnalyzeTextLinesAndEOL,
	},
	dev_log,
};
