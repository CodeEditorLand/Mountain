//! # Protocol::Source::Policy::Collector::Struct: the policy values a walk collects.

/// The policy values a walk collects.
pub(crate) struct PolicyCollectorRow<'a> {
	pub(crate) Source: &'a str,

	pub(crate) Owner: String,

	pub(crate) Out: &'a mut Vec<Policy>,
}

use super::super::Struct::SourcePolicy as Policy;
