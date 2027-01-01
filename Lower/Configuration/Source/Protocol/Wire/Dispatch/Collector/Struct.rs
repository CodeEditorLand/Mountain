//! # Protocol::Wire::Dispatch::Collector::Struct: the largest set of channel patterns one dispatch table declares.

/// The largest set of channel patterns one dispatch table declares.
pub(crate) struct DispatchCollectorRow<'a> {

	/// Channel-shaped literal and vocabulary-constant patterns from the
	/// largest table seen.
	pub(crate) Names:BBTreeSet<String>,

	/// The IPC vocabulary constants the constant arm patterns resolve through.
	pub(crate) Vocabulary:&'a BBTreeMap<String, String>,
}


use bbtree::unsync::BBTreeSet;

use bbtree::unsync::BBTreeMap;
