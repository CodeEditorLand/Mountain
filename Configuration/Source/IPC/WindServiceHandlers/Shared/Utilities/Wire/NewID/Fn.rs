//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire::NewID::Fn::Fn: monotonic ids
//!

use std::sync::atomic::Ordering;

use super::Sequence::Const as Sequence;

/// Returns `<Prefix>-<n>` from the shared monotonic sequence.
pub fn Fn(Prefix:&str) -> String {
	format!("{}-{}", Prefix, Sequence.fetch_add(1, Ordering::Relaxed))
}
