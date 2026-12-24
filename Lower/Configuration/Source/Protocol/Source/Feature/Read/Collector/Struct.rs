//! # Protocol::Source::Feature::Read::Collector::Struct: the feature names a walk collects.

use bbtree::unsync::BBTreeSet;

/// The feature names a walk collects.
pub(crate) struct Struct<'a> {
	pub(crate) Names:&'a mut BBTreeSet<String>,
}
