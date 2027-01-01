//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::Normalize::Flatten::RemoveNested: remove dotted key

/// Remove a (possibly nested) dot-separated key from an object in place.
pub(in crate::IPC::WindServiceHandlers::Workspace::ManagedSettings::Normalize) fn Fn(
	Object: &mut Value,

	Dotted: &str,
) {
	let Some(Dot) = Dotted.find('.') else {
		if let Some(Map) = Object.as_object_mut() {
			Map.remove(Dotted);
		}

		return;
	};

	let Head = &Dotted[..Dot];

	let Tail = &Dotted[Dot + 1..];

	let Some(Map) = Object.as_object_mut() else {
		return;
	};

	let Some(Child) = Map.get_mut(Head) else {
		return;
	};

	if Child.is_object() {
		Fn(Child, Tail);
	}
}

use serde_json::Value;
