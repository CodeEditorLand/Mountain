//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Debug::PayloadValue::Fn: PayloadValue
//!

/// Reads a named field from the first object payload, falling back to the
/// positional argument at `Position`.
pub(super) fn Fn(
	Arguments:&[Value],

	Name:&str,

	Position:usize,
) -> Option<Value> {
	Arguments
		.first()
		.and_then(|First| First.get(Name).cloned())
		.or_else(|| Arguments.get(Position).cloned())
}

use serde_json::Value;
