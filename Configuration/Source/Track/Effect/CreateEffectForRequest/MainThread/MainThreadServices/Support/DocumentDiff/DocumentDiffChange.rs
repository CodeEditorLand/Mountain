//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::DocumentDiff::DocumentDiffChange: one document-diff change

/// Builds one `IDocumentDiffLineChangeDTO`-shaped change for the line ranges
/// `[OriginalStart, OriginalEnd)` and `[ModifiedStart, ModifiedEnd)`. Inner
/// changes are character ranges (UTF-16 columns) for the paired lines of the
/// hunk with their common prefix/suffix removed.
pub(crate) fn Fn(
	OriginalLines: &[String],

	ModifiedLines: &[String],

	OriginalStart: usize,

	OriginalEnd: usize,

	ModifiedStart: usize,

	ModifiedEnd: usize,
) -> Value {
	let mut InnerChanges: Vec<Value> = Vec::new();

	let Paired = (OriginalEnd - OriginalStart).min(ModifiedEnd - ModifiedStart);

	for Offset in 0..Paired {
		let OriginalLine = &OriginalLines[OriginalStart + Offset];

		let ModifiedLine = &ModifiedLines[ModifiedStart + Offset];

		// A paired line that is unchanged carries no character-level inner
		// change; emitting one would produce a zero-width range.
		if OriginalLine == ModifiedLine {
			continue;
		}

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

		let OriginalStartColumn: usize = OriginalChars[..Prefix]
			.iter()
			.map(|Character| Character.len_utf16())
			.sum::<usize>()
			+ 1;

		let ModifiedStartColumn: usize = ModifiedChars[..Prefix]
			.iter()
			.map(|Character| Character.len_utf16())
			.sum::<usize>()
			+ 1;

		let OriginalEndColumn: usize = OriginalChars
			[..OriginalChars.len() - Suffix]
			.iter()
			.map(|Character| Character.len_utf16())
			.sum::<usize>()
			+ 1;

		let ModifiedEndColumn: usize = ModifiedChars
			[..ModifiedChars.len() - Suffix]
			.iter()
			.map(|Character| Character.len_utf16())
			.sum::<usize>()
			+ 1;

		InnerChanges.push(json!({
			"modifiedRange": {
				"endColumn": ModifiedEndColumn,
				"endLineNumber": ModifiedStart + Offset + 1,
				"startColumn": ModifiedStartColumn,
				"startLineNumber": ModifiedStart + Offset + 1,
			},
			"originalRange": {
				"endColumn": OriginalEndColumn,
				"endLineNumber": OriginalStart + Offset + 1,
				"startColumn": OriginalStartColumn,
				"startLineNumber": OriginalStart + Offset + 1,
			},
		}));
	}

	json!({
		"innerChanges": InnerChanges,
		"modifiedRange": {
			"endColumn": 1,
			"endLineNumber": ModifiedEnd + 1,
			"startColumn": 1,
			"startLineNumber": ModifiedStart + 1,
		},
		"originalRange": {
			"endColumn": 1,
			"endLineNumber": OriginalEnd + 1,
			"startColumn": 1,
			"startLineNumber": OriginalStart + 1,
		},
	})
}

use serde_json::{Value, json};

#[cfg(test)]
mod Test {
	/// An identical paired line produces no zero-width inner change; differing
	/// paired lines keep their UTF-16 columns.
	#[test]
	fn Skips_Inner_Change_For_Unchanged_Paired_Line() {
		let Original: Vec<String> =
			["same", "old"].iter().map(|Line| Line.to_string()).collect();

		let Modified: Vec<String> =
			["same", "new"].iter().map(|Line| Line.to_string()).collect();

		let Change = super::Fn(&Original, &Modified, 0, 2, 0, 2);

		let Inner = Change["innerChanges"].as_array().expect("inner changes");

		assert_eq!(Inner.len(), 1);

		assert_eq!(Inner[0]["originalRange"]["startLineNumber"], 2);

		assert_eq!(Inner[0]["originalRange"]["startColumn"], 1);

		assert_eq!(Inner[0]["originalRange"]["endColumn"], 4);

		assert_eq!(Inner[0]["modifiedRange"]["startLineNumber"], 2);

		assert_eq!(Inner[0]["modifiedRange"]["endColumn"], 4);
	}
}
