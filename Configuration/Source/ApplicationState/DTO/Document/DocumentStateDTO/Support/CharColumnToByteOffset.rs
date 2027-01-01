//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::Support::CharColumnToByteOffset: CharColumnToByteOffset

/// Converts a 0-based character column into a byte offset within one line.
pub(crate) fn Fn(Line:&str, Column:usize) -> usize {

	Line.char_indices().nth(Column).map_or(Line.len(), |(Offset, _)| Offset)
}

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
