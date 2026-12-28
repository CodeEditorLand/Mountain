//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::Normalize::Flatten::ReadNested: read dotted key

/// Read a (possibly nested) dot-separated key from an object.
pub(in crate::IPC::WindServiceHandlers::Workspace::ManagedSettings::Normalize) fn Fn<
	'A,

>(
	Object:&'A Value,

	Dotted:&str,
) -> Option<&'A Value> {

	let mut Current = Object;

	for Segment in Dotted.split('.') {
		Current = Current.as_object()?.get(Segment)?;
	}

	Some(Current)
}

use serde_json::Value;
