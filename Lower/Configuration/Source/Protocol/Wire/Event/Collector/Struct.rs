//! # Protocol::Wire::Event::Collector::Struct: the emitted names a walk collects.

/// The emitted names a walk collects.
pub(crate) struct EventCollectorRow<'a> {

	/// Emitted event names collected from literal `.emit` calls.
	pub(crate) Names:&'a mut BBTreeSet<String>,
}

use bbtree::unsync::BBTreeSet;
