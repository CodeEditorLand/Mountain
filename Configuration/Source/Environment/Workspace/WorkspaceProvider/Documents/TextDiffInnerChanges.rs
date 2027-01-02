//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Documents::TextDiffInnerChanges: builds the character-level changes for one line-level hunk between `[OriginalStart, OriginalEnd)` and `[ModifiedStart, ModifiedEnd)`

/// Builds the character-level changes for one line-level hunk between
/// `[OriginalStart, OriginalEnd)` and `[ModifiedStart, ModifiedEnd)`.
///
/// Only paired lines (the first `min(original, modified)` lines of the hunk)
/// are compared; a pure insertion or deletion has no paired line and yields
/// `None`. For each pair the common prefix and suffix are trimmed and the
/// remaining span becomes one `TextDiffInnerChange` with zero-based
/// `{ start, end }` positions (`line` is the absolute zero-based document line,
/// `character` is the zero-based UTF-16 column, matching the outer line-range
/// shape and VS Code `IRange` columns). An equal pair contributes nothing.
pub(crate) fn Fn(
	Original:&[String],

	Modified:&[String],

	OriginalStart:usize,

	OriginalEnd:usize,

	ModifiedStart:usize,

	ModifiedEnd:usize,
) -> Option<Vec<Common::Workspace::DTO::TextDiff::TextDiffInnerChange::TextDiffTextDiffInnerChange>>
{
	let Paired = OriginalEnd
		.saturating_sub(OriginalStart)
		.min(ModifiedEnd.saturating_sub(ModifiedStart));

	let mut Changes = Vec::new();

	for Offset in 0..Paired {
		let OriginalIndex = OriginalStart + Offset;

		let ModifiedIndex = ModifiedStart + Offset;

		let Some(OriginalLine) = Original.get(OriginalIndex) else {
			continue;
		};

		let Some(ModifiedLine) = Modified.get(ModifiedIndex) else {
			continue;
		};

		let OriginalChars: Vec<char> = OriginalLine.chars().collect();

		let ModifiedChars: Vec<char> = ModifiedLine.chars().collect();

		let mut Prefix = 0usize;

		while Prefix < OriginalChars.len()
			&& Prefix < ModifiedChars.len()
			&& OriginalChars[Prefix] == ModifiedChars[Prefix]
		{
			Prefix += 1;
		}

		let mut Suffix = 0usize;

		while Suffix < OriginalChars.len().saturating_sub(Prefix)
			&& Suffix < ModifiedChars.len().saturating_sub(Prefix)
			&& OriginalChars[OriginalChars.len() - 1 - Suffix]
				== ModifiedChars[ModifiedChars.len() - 1 - Suffix]
		{
			Suffix += 1;
		}

		if Prefix == OriginalChars.len() && Prefix == ModifiedChars.len() {
			continue;
		}

		let ColumnsOf = |Chars: &[char]| -> usize {
			Chars.iter().map(|Character| Character.len_utf16()).sum()
		};

		let OriginalStartColumn = ColumnsOf(&OriginalChars[..Prefix]);

		let ModifiedStartColumn = ColumnsOf(&ModifiedChars[..Prefix]);

		let OriginalEndColumn =
			ColumnsOf(&OriginalChars[..OriginalChars.len() - Suffix]);

		Changes.push(
			Common::Workspace::DTO::TextDiff::TextDiffInnerChange::TextDiffTextDiffInnerChange {
				ModifiedRange:json!({
					"end": {
						"character": ColumnsOf(&ModifiedChars[..ModifiedChars.len() - Suffix]),
						"line": ModifiedIndex,
					},
					"start": {
						"character": ModifiedStartColumn,
						"line": ModifiedIndex,
					},
				}),

				OriginalRange:json!({
					"end": {
						"character": OriginalEndColumn,
						"line": OriginalIndex,
					},
					"start": {
						"character": OriginalStartColumn,
						"line": OriginalIndex,
					},
				}),
			},
		);
	}

	if Changes.is_empty() { None } else { Some(Changes) }
}

use serde_json::json;
