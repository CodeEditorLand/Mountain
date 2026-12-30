//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Product::ProductRouter::Identity_Overlay::Fn: Identity_Overlay

/// Resolves every identity field through the frozen descriptor, then the
/// generated tier table.
pub(super) fn Fn() -> Map<String, Value> {
	let mut Fields = Map::new();

	for (Field, Tier_Key) in super::Identity_Fields::Const {
		if let Some(Resolved) = super::Frozen_Identity::Fn(Field)
			.or_else(|| crate::LandFixTier::Baked.Resolve(*Tier_Key))
		{
			Fields.insert((*Field).to_string(), Value::String(Resolved));
		}
	}

	Fields
}

use serde_json::{Map, Value, json};
