//! # Protocol::Source::Policy::Collector::Struct: the policy values a walk collects.

use super::super::Struct::Struct as Policy;

/// The policy values a walk collects.
pub(crate) struct Struct<'a> {
	pub(crate) Source:&'a str,

	pub(crate) Owner:String,

	pub(crate) Out:&'a mut Vec<Policy>,
}
