//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Runtime::Lookup: dotted-path lookups

/// Looks `Path` up as a dot-separated path in `Node`.
pub(crate) fn Dotted<'a>(Node: &'a Value, Path: &str) -> Option<&'a Value> {
	Path.split('.').try_fold(Node, |Current, Key| Current.get(Key))
}

/// Looks `Path` up as a dot-separated path in `Node`; `Null` counts as absent.
pub(crate) fn DottedValue(Node: &Value, Path: &str) -> Option<Value> {
	let mut Current = Node;

	for Segment in Path.split('.') {
		Current = Current.get(Segment)?;
	}

	if Current.is_null() { None } else { Some(Current.clone()) }
}

/// Looks `Path` up as a dot-separated path starting at the map `Node`.
pub(crate) fn DottedMap<'a>(
	Node: &'a Map<String, Value>,

	Path: &str,
) -> Option<&'a Value> {
	let mut Parts = Path.split('.');

	let mut Current = Node.get(Parts.next()?)?;

	for Segment in Parts {
		Current = Current.get(Segment)?;
	}

	Some(Current)
}

use serde_json::{Map, Value};
