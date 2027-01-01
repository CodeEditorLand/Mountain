//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Debug::PayloadHandle::Fn: PayloadHandle

/// Reads a numeric handle payload field from either an object payload or a
/// positional argument.
pub(super) fn Fn(
	Arguments: &[Value],

	Name: &str,

	Position: usize,
) -> Option<u32> {
	super::PayloadValue::Fn(Arguments, Name, Position)
		.and_then(|Value| super::HandleOf::Fn(&Value))
}

use serde_json::Value;
