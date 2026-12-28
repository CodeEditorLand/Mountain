//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::DocumentDiff::DocumentDiffChanges: hunk changes from line pairs

/// Turns matched line pairs into one change per hunk between matches.
pub(crate) fn Fn(
	Original:&[String],

	Modified:&[String],

	Pairs:&[(usize, usize)],
) -> Vec<Value> {

	let mut Changes:Vec<Value> = Vec::new();

	let mut OriginalStart = 0usize;

	let mut ModifiedStart = 0usize;

	for &(OriginalMatch, ModifiedMatch) in Pairs {
		if OriginalStart < OriginalMatch || ModifiedStart < ModifiedMatch {
			Changes.push(DocumentDiffChange(
				Original,

				Modified,

				OriginalStart,

				OriginalMatch,

				ModifiedStart,

				ModifiedMatch,
			));
		}

		OriginalStart = OriginalMatch + 1;

		ModifiedStart = ModifiedMatch + 1;
	}

	if OriginalStart < Original.len() || ModifiedStart < Modified.len() {
		Changes.push(DocumentDiffChange(
			Original,

			Modified,

			OriginalStart,

			Original.len(),

			ModifiedStart,

			Modified.len(),
		));
	}

	Changes
}

use serde_json::Value;

use super::DocumentDiffChange::Fn as DocumentDiffChange;
