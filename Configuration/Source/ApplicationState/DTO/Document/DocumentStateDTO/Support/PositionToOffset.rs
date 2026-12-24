//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::Support::PositionToOffset: PositionToOffset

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
use crate::ApplicationState::DTO::Document::DocumentStateDTO::Support::CharColumnToByteOffset::Fn as CharColumnToByteOffset;

/// Converts line/column position to byte offset in text.
/// VSCode LSP uses 0-based line numbers and 0-based column numbers.
/// This function matches that convention.
pub(in super::super) fn Fn(
	Text:&str,

	EOL:&str,

	LineNumber:&usize,

	Column:&usize,
) -> usize {
	let Lines:Vec<&str> = Text.split(EOL).collect();

	let EOLLength = EOL.len();

	let mut Offset = 0;

	// Add length of all preceding lines plus their EOL markers
	for LineIndex in 0..*LineNumber {
		if LineIndex < Lines.len() {
			Offset += Lines[LineIndex].len() + EOLLength;
		}
	}

	// Add column offset within the current line
	if *LineNumber < Lines.len() {
		Offset += CharColumnToByteOffset(Lines[*LineNumber], *Column);
	}

	Offset
}
