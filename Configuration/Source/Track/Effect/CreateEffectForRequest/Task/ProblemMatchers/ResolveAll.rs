//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::ProblemMatchers::ResolveAll: matcher-list resolver
//!
//! ## Contract
//!
//! - `Fn(&[Value], &str) -> Vec<Matcher::Struct>`: resolves every declared
//!   problem matcher at spawn, in declaration order, using `FallbackOwner` for
//!   inline definitions without an `owner`, against the built-in table only.
//! - `With(&[Value], &str, &Contributions::Struct) -> Vec<Matcher::Struct>`:
//!   the same resolution with extension-contributed named matchers and patterns
//!   available.
//!
//! ## Limits
//!
//! - Unknown named matchers, invalid regexps and malformed definitions are
//!   logged with `dev_log!` and skipped; the remaining matchers still run.

/// Resolves every declared matcher against the built-in table, logging and
/// skipping invalid definitions.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Fn(
	Definitions:&[Value],

	FallbackOwner:&str,
) -> Vec<super::Matcher::Struct> {

	With(Definitions, FallbackOwner, &super::Contributions::Struct::default())
}

/// Resolves every declared matcher against the built-in table plus extension
/// contributions, logging and skipping invalid definitions.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn With(
	Definitions:&[Value],

	FallbackOwner:&str,

	Contributions:&super::Contributions::Struct,
) -> Vec<super::Matcher::Struct> {

	let mut Resolved = Vec::new();

	for Definition in Definitions {
		if let Some(Matcher) = super::Matcher::Struct::ResolveWith(
			Definition,

			FallbackOwner,

			Contributions,
		) {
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
