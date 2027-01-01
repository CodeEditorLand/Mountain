//! # Protocol::Source::Feature::Read::Collector::Struct: the feature names a walk collects.

/// The feature names a walk collects.
pub(crate) struct ReadCollector<'a> {
	pub(crate) Names: &'a mut BBTreeSet<String>,
}

use bbtree::unsync::BBTreeSet;
