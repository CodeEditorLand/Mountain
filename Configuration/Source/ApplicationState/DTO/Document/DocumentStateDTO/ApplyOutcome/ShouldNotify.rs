//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::ApplyOutcome::ShouldNotify: ShouldNotify

impl Enum {
	/// Whether a change with this outcome should be forwarded to Cocoon.
	/// A stale change carries no new content, so nothing is sent.
	pub fn ShouldNotify(&self) -> bool { matches!(self, Self::Applied) }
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
use crate::ApplicationState::DTO::Document::DocumentStateDTO::ApplyOutcome::Enum;
