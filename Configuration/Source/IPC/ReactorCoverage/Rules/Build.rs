//! # LibraryMountain::IPC::ReactorCoverage::Rules::Build: assemble the rule table
//!
//! ## Contract
//!
//! - `Fn()` MUST concatenate `Discard::Fn()`, `Alias::Fn()`, `Delegate::Fn()`
//!   and `Native::Fn()` in that order, preserving each group's declaration
//!   order.
//!
//! ## Limits
//!
//! - Pure table assembly; no deduplication beyond what each group does, so
//!   equal-priority duplicates are resolved by declaration order in `Policy`.

/// Build the complete coverage rule table.
pub fn Fn() -> Vec<Reactor::Coverage::Rule::Rule> {
	let mut rules = Vec::new();

	rules.extend(super::Discard::Fn());

	rules.extend(super::Alias::Fn());

	rules.extend(super::Delegate::Fn());

	rules.extend(super::Native::Fn());

	rules
}