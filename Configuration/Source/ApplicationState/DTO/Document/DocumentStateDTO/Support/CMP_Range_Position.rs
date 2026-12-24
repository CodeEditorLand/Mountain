//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::Support::CMP_Range_Position: CMP_Range_Position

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

/// Compares two RPC ranges to determine their order in the document.
/// Returns negative if a comes before b, zero if equal, positive if a comes
/// after b.
pub(in super::super) fn Fn(A:&RPCRangeDTO, B:&RPCRangeDTO) -> std::cmp::Ordering {
	A.StartLineNumber
		.cmp(&B.StartLineNumber)
		.then_with(|| A.StartColumn.cmp(&B.StartColumn))
}
