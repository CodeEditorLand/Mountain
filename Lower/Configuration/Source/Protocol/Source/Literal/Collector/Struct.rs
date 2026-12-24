//! # Protocol::Source::Literal::Collector::Struct: the literals a walk collects.

use super::super::Struct::Struct;

/// The literals a walk collects.
pub(crate) struct Struct {
	pub(crate) Source:String,

	pub(crate) Owner:String,

	pub(crate) Out:Vec<Struct>,
}
