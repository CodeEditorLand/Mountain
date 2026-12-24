//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::Support::CharColumnToByteOffset: CharColumnToByteOffset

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

/// Converts a 0-based character column into a byte offset within one line.
pub(in super::super) fn Fn(Line:&str, Column:usize) -> usize {
	Line.char_indices().nth(Column).map_or(Line.len(), |(Offset, _)| Offset)
}
