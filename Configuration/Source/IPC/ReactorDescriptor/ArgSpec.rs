//! # ReactorDescriptor::ArgSpec: one declared argument

/// One argument declared by a `CommandDescriptor`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ArgumentSpec {
	/// Human-facing argument name used in missing/invalid errors.
	pub name: &'static str,

	/// Where the argument comes from.
	pub source: ArgSource::ArgumentSource,

	/// Expected decoded kind.
	pub kind: ArgKind::ArgumentKind,

	/// Whether a missing argument is an error.
	pub required: bool,
}

use super::{ArgKind, ArgSource};
