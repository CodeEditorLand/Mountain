//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Product::ProductRouter::Identity_Overlay::Fn: Identity_Overlay
//!

/// Resolves every identity field through the frozen descriptor, then the
/// generated tier table.
pub(super) fn Fn() -> Map<String, Value> {
	let mut Fields = Map::new();

	for (Field, Tier_Key) in super::Identity_Fields::Const {
		let Resolved = super::Frozen_Identity::Fn(Field)
			.or_else(|| crate::LandFixTier::Resolve(*Tier_Key));

		if let Some(Resolved) = Resolved {
			Fields.insert((*Field).to_string(), Value::String(Resolved));
		}
	}

	Fields
}

use serde_json::{Map, Value, json};
