//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Evaluate::CompiledRegex: compiled when-clause regex cache

/// Compiled when-clause regexes, keyed by `(pattern, flags)`.
///
/// Flags are the normalized subset of `i` (case-insensitive), `m` (multiline)
/// and `s` (dot matches newline) kept by the tokenizer; they become inline
/// Rust-regex flags. An invalid pattern yields `None`.
pub(super) fn Fn(Pattern:&str, Flags:&str) -> Option<regex::Regex> {
	static Compiled:LazyLock<
		RwLock<bbtree::unsync::BBTreeMap<(String, String), regex::Regex>>,
	> = LazyLock::new(|| RwLock::new(bbtree::unsync::BBTreeMap::new()));

	let Key = (Pattern.to_string(), Flags.to_string());

	if let Some(Expression) =
		Compiled.read().ok().and_then(|Cache| Cache.get(&Key).cloned())
	{
		return Some(Expression);
	}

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

	let Expression = regex::Regex::new(&Source).ok()?;

	if let Ok(mut Cache) = Compiled.write() {
		Cache.insert(Key, Expression.clone());
	}

	Some(Expression)
}

use std::sync::{LazyLock, RwLock};
