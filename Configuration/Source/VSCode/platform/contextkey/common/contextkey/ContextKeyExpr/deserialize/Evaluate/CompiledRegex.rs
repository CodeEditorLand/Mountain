//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Evaluate::CompiledRegex: compiled when-clause regex cache

/// Compiled when-clause regexes, keyed by `(pattern, case-insensitive)`.
/// Context keys are evaluated on every UI state change; compiling the same
/// regex on each evaluation was pure waste.
pub(super) fn Fn(Pattern:&str, CaseInsensitive:bool) -> Option<regex::Regex> {

	static Compiled:LazyLock<
		RwLock<bbtree::unsync::BBTreeMap<(String, bool), regex::Regex>>,

	> = LazyLock::new(|| RwLock::new(bbtree::unsync::BBTreeMap::new()));

	let Key = (Pattern.to_string(), CaseInsensitive);

	if let Some(Expression) =
		Compiled.read().ok().and_then(|Cache| Cache.get(&Key).cloned())

	{
		return Some(Expression);
	}

	let Source = if CaseInsensitive {
		format!("(?i){}", Pattern)
	} else {
		Pattern.to_string()
	};

	let Expression = regex::Regex::new(&Source).ok()?;

	if let Ok(mut Cache) = Compiled.write() {
		Cache.insert(Key, Expression.clone());
	}

	Some(Expression)
}

use std::sync::{LazyLock, RwLock};
