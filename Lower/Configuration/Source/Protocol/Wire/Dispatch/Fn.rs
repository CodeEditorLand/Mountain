//! # Protocol::Wire::Dispatch::Fn: the channels the dispatch table arms name.

use std::{collections::BTreeMap, path::Path};
use bbtree::unsync::BBTreeSet;
use super::Source::Const as SOURCE;
use super::Vocabulary::Const as VOCABULARY;
use super::Collector::Struct::Struct as Collector;
use super::Read::VocabularyAt::Fn as VocabularyAt;

/// The channels the dispatch table arms name.
///
/// # Errors
///
/// Returns the error from `Track::Syntax::Read` when the file cannot be read or
/// parsed, or a message when no dispatch table with literal arms is found.
pub fn Fn(Root:&Path) -> Result<BBTreeSet<String>, Vec<String>> {
	let Parsed = crate::Track::Syntax::Read::Fn(&Root.join(SOURCE))?;

	let Vocabulary = VocabularyAt(&Root.join(VOCABULARY));

	let mut Found =
		Collector { Names:BBTreeSet::new(), Vocabulary:&Vocabulary };

	syn::visit::Visit::visit_file(&mut Found, &Parsed);

	match Found.Names.is_empty() {
		true => {
			Err(vec![format!(
				"`{SOURCE}` has no dispatch table with channel arms"
			)])
		},

		false => Ok(Found.Names),
	}
}
