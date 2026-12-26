//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::ProblemMatchers::ResolveAll: matcher-list resolver
//!
//! ## Contract
//!
//! - `Fn(&[Value], &str) -> Vec<Matcher::Struct>`: resolves every declared
//!   problem matcher at spawn, in declaration order, using `FallbackOwner` for
//!   inline definitions without an `owner`.
//!
//! ## Limits
//!
//! - Unknown named matchers, invalid regexps and malformed definitions are
//!   logged with `dev_log!` and skipped; the remaining matchers still run.

/// Resolves every declared matcher, logging and skipping invalid definitions.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Fn(
	Definitions:&[Value],

	FallbackOwner:&str,
) -> Vec<super::Matcher::Struct> {
	let mut Resolved = Vec::new();

	for Definition in Definitions {
		if let Some(Matcher) =
			super::Matcher::Struct::Resolve(Definition, FallbackOwner)
		{
			Resolved.push(Matcher);
		} else {
			crate::dev_log!(
				"task",
				"warn: [Task.ProblemMatchers] skipping unresolved or invalid \
				 problem matcher: {}",
				Definition
			);
		}
	}

	Resolved
}

use serde_json::Value;
