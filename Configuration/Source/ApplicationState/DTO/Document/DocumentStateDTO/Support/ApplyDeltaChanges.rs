//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::Support::ApplyDeltaChanges: ApplyDeltaChanges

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
use crate::ApplicationState::DTO::Document::DocumentStateDTO::Support::ApplyLineLocalChanges::Fn as ApplyLineLocalChanges;
use crate::ApplicationState::DTO::Document::DocumentStateDTO::Support::PositionToOffset::Fn as PositionToOffset;
use crate::ApplicationState::DTO::Document::DocumentStateDTO::Support::CMP_Range_Position::Fn as CMP_Range_Position;

/// Applies delta changes to the document text and returns the updated lines.
///
/// Single-line edits whose replacement text has no line break are applied
/// directly to cloned lines, avoiding a full `join`/re-split on every
/// keystroke. Multi-line edits join the document, sort changes in reverse
/// start order so earlier edits do not shift later offsets, convert
/// line/column positions to byte offsets, apply each delete-and-insert, and
/// split the result back into lines. Invalid or out-of-range ranges are logged
/// and skipped.
pub(in super::super) fn Fn(
	Lines:&[String],

	EOL:&str,

	RPCChange:&[RPCModelContentChangeDTO],
) -> Vec<String> {
	// If no changes, return original lines without touching the text.
	if RPCChange.is_empty() {
		return Lines.to_vec();
	}

	// Line-local fast path: every edit stays on one existing line and inserts
	// no newline, so the line vector's shape does not change.
	let IsLineLocal = RPCChange.iter().all(|Change| {
		Change.Range.StartLineNumber == Change.Range.EndLineNumber
			&& Change.Range.StartLineNumber < Lines.len()
			&& !Change.Text.contains('\n')
			&& !Change.Text.contains('\r')
	});

	if IsLineLocal {
		return ApplyLineLocalChanges(Lines, RPCChange);
	}

	// Join lines into full text for offset-based manipulation
	let mut ResultText = Lines.join(EOL);

	// Sort changes in reverse order of position to prevent offset corruption
	// When applying multiple changes, earlier changes shift positions for later
	// changes. By applying from end to beginning, all offsets remain valid.
	let mut SortedChanges:Vec<&RPCModelContentChangeDTO> =
		RPCChange.iter().collect();

	SortedChanges.sort_by(|a, b| CMP_Range_Position(&b.Range, &a.Range));

	// Apply each change to the text
	for Change in SortedChanges {
		// Convert (line, column) to byte offset
		let StartOffset = PositionToOffset(
			&ResultText,
			EOL,
			&Change.Range.StartLineNumber,
			&Change.Range.StartColumn,
		);

		let EndOffset = PositionToOffset(
			&ResultText,
			EOL,
			&Change.Range.EndLineNumber,
			&Change.Range.EndColumn,
		);

		// Validate offsets
		if StartOffset > EndOffset {
			dev_log!(
				"model",
				"error: invalid range: start ({}) > end ({}) for text length \
				 {}",
				StartOffset,
				EndOffset,
				ResultText.len()
			);

			continue;
		}

		let TextLength = ResultText.len();

		if StartOffset > TextLength || EndOffset > TextLength {
			dev_log!(
				"model",
				"error: out of bounds: start ({}) or end ({}) exceeds text \
				 length {}",
				StartOffset,
				EndOffset,
				TextLength
			);

			continue;
		}

		// Remove old text and insert new text
		// Safe slice operation: validated offsets above
		let OldText = ResultText.as_bytes();

		ResultText = String::from_utf8_lossy(
			&[
				&OldText[..StartOffset],
				Change.Text.as_bytes(),
				&OldText[EndOffset..],
			]
			.concat(),
		)
		.into_owned();
	}

	// Re-split the result into lines
	AnalyzeTextLinesAndEOL(&ResultText).0
}
