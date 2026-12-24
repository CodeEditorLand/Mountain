//! # LibraryMountain::RPC::Generated::Gate::Scanning::Route_Classified: read the Water route partition
//!
//! ## Contract
//!
//! - `Fn(WaterDir) -> Result<BBTreeSet<String>, String>`: reads the Water route
//!   partition (`<WaterDir>/Coverage.json` `route`: `observed` union
//!   `policySkipped` union `unobservable` union `control`).
//! - Refuses a missing or malformed `Coverage.json` or a missing route key with
//!   `mountain_route: <path>: ...`.

use std::path::Path;

use bbtree::unsync::BBTreeSet;

/// Reads the Water route partition (`<WaterDir>/Coverage.json` `route`).
///
/// A `Passthrough` row is classified only when the route partition classifies
/// it (`observed`, `policySkipped`, `unobservable` or `control`); the route
/// partition is the single owner of that decision and Mountain keeps no local
/// ledger.
pub(crate) fn Fn(
	WaterDir:&Path,
) -> Result<BBTreeSet<String>, String> {
	let Path = WaterDir.join("Coverage.json");

	let Text = std::fs::read_to_string(&Path).map_err(|Error| {
		format!("mountain_route: {}: {Error}", Path.display())
	})?;

	let Document:serde_json::Value =
		serde_json::from_str(&Text).map_err(|Error| {
		format!("mountain_route: {}: {Error}", Path.display())
	})?;

	let Route =
		Document
			.get("route")
			.and_then(serde_json::Value::as_object)
			.ok_or_else(|| {
			format!(
				"mountain_route: {}: missing route partition",
				Path.display()
			)
		})?;

	let mut Classified = BBTreeSet::new();

	for Key in ["observed", "policySkipped", "unobservable", "control"] {
		let Items =
			Route
				.get(Key)
				.and_then(serde_json::Value::as_array)
				.ok_or_else(|| {
				format!(
					"mountain_route: {}: route.{} missing",
					Path.display(),
					Key
				)
			})?;

		for Item in Items {
			if let Some(Name) = Item.as_str() {
				if !Name.is_empty() {
					Classified.insert(Name.to_string());
				}
			}
		}
	}

	Ok(Classified)
}
