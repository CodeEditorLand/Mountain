//! # LibraryMountain::VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset: UTF-16 position to byte offset

/// Resolve `(line, character)` to an absolute byte offset in `Source`.
/// `character` is counted in **UTF-16 code units** to match VS Code's
/// `Range`/`Position` semantics. Falls back to EOF when line/character
/// exceeds the source length.
pub(crate) fn Fn(
	LineOffsets: &[usize],

	Source: &str,

	Line: usize,

	Character: usize,
) -> usize {
	if Line >= LineOffsets.len() {
		return Source.len();
	}

	let LineStart = LineOffsets[Line];

	// VS Code's `_computeLineOffsets` ends a CRLF line before its `\r`
	// (`positionToOffsetImpl.ts:83-94`): the line text excludes both line
	// terminators, while a lone `\r` on the last line is ordinary text.
	let LineEnd = if Line + 1 < LineOffsets.len() {
		let Newline = LineOffsets[Line + 1].saturating_sub(1);

		if Newline > LineStart
			&& Source.as_bytes().get(Newline - 1) == Some(&b'\r')
		{
			Newline - 1
		} else {
			Newline
		}
	} else {
		Source.len()
	};

	let LineText = &Source[LineStart..LineEnd.min(Source.len())];

	let mut UTF16Count: usize = 0;

	for (ByteOffset, Char) in LineText.char_indices() {
		if UTF16Count >= Character {
			return LineStart + ByteOffset;
		}

		UTF16Count += Char.len_utf16();
	}

	LineStart + LineText.len()
}
