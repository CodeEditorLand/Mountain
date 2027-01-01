//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::Support::PositionToOffset: PositionToOffset

/// Converts line/column position to byte offset in text.
/// VSCode LSP uses 0-based line numbers and 0-based column numbers.
/// This function matches that convention.
pub(crate) fn Fn(
	Text: &str,

	EOL: &str,

	LineNumber: &usize,

	Column: &usize,
) -> usize {
	let Lines: Vec<&str> = Text.split(EOL).collect();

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

use Common::{Error::Common as Error_Common, Utility::URLSerializationHelper};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::{
	ApplicationState::{
		DTO::Document::{
			DocumentStateDTO::Support::CharColumnToByteOffset::Fn as CharColumnToByteOffset,
			RPCModelContentChangeDTO::DocumentRPCModelContentChangeDTORowType as RPCModelContentChangeDTO,
			RPCRangeDTO::DocumentRPCRangeDTORowType as RPCRangeDTO,
		},
		Internal::TextProcessing::Fn as AnalyzeTextLinesAndEOL,
	},
	dev_log,
};
