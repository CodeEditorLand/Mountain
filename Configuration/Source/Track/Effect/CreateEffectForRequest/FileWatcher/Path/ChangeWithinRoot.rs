//! # CreateEffectForRequest::FileWatcher::Path::ChangeWithinRoot: watch root containment check

/// Whether `Change` is the watch root or below it.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Files::FileWatcher) fn Fn(
	Root: &str,

	Change: &str,
) -> bool {
	let Root = Root.trim_end_matches('/');

	let Change = Change.trim_end_matches('/');

	if Root.is_empty() {
		return true;
	}

	Change == Root || Change.starts_with(&format!("{}/", Root))
}
