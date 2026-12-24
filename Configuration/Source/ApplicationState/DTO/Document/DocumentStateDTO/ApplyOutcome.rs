//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::ApplyOutcome: ApplyOutcome

/// The outcome of applying a set of changes to a document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	/// The changes were newer than the stored version and have been applied.
	Applied,

	/// The changes were at or behind the stored version and were ignored.
	Stale,
}

pub mod ShouldNotify;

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
