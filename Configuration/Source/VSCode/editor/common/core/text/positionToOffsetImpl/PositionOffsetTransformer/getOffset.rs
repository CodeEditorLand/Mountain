//! # LibraryMountain::VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset: line-offset text position helpers
//!
//! ## Contract
//!
//! - `ComputeLineOffsets(<Source>) -> Vec<usize>`: byte offset of each line
//!   start; the result always has at least one entry (`[0]`).
//! - `LinePosToOffset(<LineOffsets>, <Source>, <Line>, <Character>) -> usize`:
//!   resolves a zero-based line and UTF-16 `Character` to an absolute byte
//!   offset; an out-of-range line returns `Source.len()`, and a character past
//!   the line end returns the line end.
//! - `SURFACE`: `VSCode/editor/common/core/text/positionToOffsetImpl/
//!   PositionOffsetTransformer/getOffset` (upstream counterpart:
//!   `vs/editor/common/core/text/positionToOffsetImpl.ts`
//!   `PositionOffsetTransformer.getOffset` / `_computeLineOffsets`).
//! - Refuses out-of-range line/character with EOF or line end (mechanism: early
//!   `return`).
//!
//! ## Limits
//!
//! - Does not strip a `\r` from CRLF line text; the line end excludes only
//!   `\n`.
//! - Counts `Character` in UTF-16 code units, so a surrogate pair counts as
//!   two.

/// Surface id of this module in the `VSCode/<module-path>/<Symbol>/<member>`
/// grammar.
pub const SURFACE:&str = "VSCode/editor/common/core/text/positionToOffsetImpl/PositionOffsetTransformer/getOffset";

/// Pre-compute the byte offset of the start of every line in `Source`.
/// The returned vec always has at least one entry (`[0]`).
pub(crate) fn ComputeLineOffsets(Source:&str) -> Vec<usize> {
	let mut Offsets = Vec::with_capacity(Source.len() / 40 + 1);

	Offsets.push(0);

	for (Index, Byte) in Source.bytes().enumerate() {
		if Byte == b'\n' {
			Offsets.push(Index + 1);
		}
	}

	Offsets
}

/// Resolve `(line, character)` to an absolute byte offset in `Source`.
/// `character` is counted in **UTF-16 code units** to match VS Code's
/// `Range`/`Position` semantics. Falls back to EOF when line/character
/// exceeds the source length.
pub(crate) fn LinePosToOffset(
	LineOffsets:&[usize],

	Source:&str,

	Line:usize,

	Character:usize,
) -> usize {
	if Line >= LineOffsets.len() {
		return Source.len();
	}

	let LineStart = LineOffsets[Line];

	let LineEnd = if Line + 1 < LineOffsets.len() {
		LineOffsets[Line + 1].saturating_sub(1)
	} else {
		Source.len()
	};

	let LineText = &Source[LineStart..LineEnd.min(Source.len())];

	let mut Utf16Count:usize = 0;

	for (ByteOffset, Char) in LineText.char_indices() {
		if Utf16Count >= Character {
			return LineStart + ByteOffset;
		}

		Utf16Count += Char.len_utf16();
	}

	LineStart + LineText.len()
}
