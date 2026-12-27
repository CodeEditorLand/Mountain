//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Evaluate::CompiledRegex: compiled when-clause regex cache

/// Compiled when-clause regexes, keyed by `(pattern, flags)`.
///
/// Flags are the normalized subset of `i` (case-insensitive), `m` (multiline)
/// and `s` (dot matches newline) kept by the tokenizer; they become inline
/// Rust-regex flags. Compilation and caching delegate to the shared bounded
/// `Hosted::Regex::Cache::Fn` (least-recently-used, 256 entries, bounded
/// compiled-program/DFA/nesting limits), replacing the previous unbounded
/// local map. An invalid pattern yields `None`.
pub(super) fn Fn(Pattern:&str, Flags:&str) -> Option<regex::Regex> {
	let mut Active = String::new();

	for Flag in Flags.chars() {
		if matches!(Flag, 'i' | 'm' | 's') && !Active.contains(Flag) {
			Active.push(Flag);
		}
	}

	let Source = if Active.is_empty() {
		Pattern.to_string()
	} else {
		format!("(?{}){}", Active, Pattern)
	};

	Hosted::Regex::Cache::Fn(&Source)
		.ok()
		.map(|Compiled| (*Compiled).clone())
}
