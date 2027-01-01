//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::DocumentDiff::DocumentDiffCoarse: coarse prefix/suffix diff

/// Coarse fallback: one change block with the common prefix and suffix removed.
pub(crate) fn Fn(Original:&[String], Modified:&[String]) -> Vec<Value> {

	let mut Prefix = 0usize;

	while Prefix < Original.len()

		&& Prefix < Modified.len()

		&& Original[Prefix] == Modified[Prefix]
	{
		Prefix += 1;
	}

	let mut Suffix = 0usize;

	while Suffix < Original.len().saturating_sub(Prefix)

		&& Suffix < Modified.len().saturating_sub(Prefix)

		&& Original[Original.len() - 1 - Suffix]
			== Modified[Modified.len() - 1 - Suffix]
	{
		Suffix += 1;
	}

	let OriginalEnd = Original.len() - Suffix;

	let ModifiedEnd = Modified.len() - Suffix;

	if Prefix == OriginalEnd && Prefix == ModifiedEnd {
		return Vec::new();
	}

	vec![DocumentDiffChange(
		Original,

		Modified,

		Prefix,

		OriginalEnd,

		Prefix,

		ModifiedEnd,
	)]
}

use serde_json::Value;

use super::DocumentDiffChange::Fn as DocumentDiffChange;
