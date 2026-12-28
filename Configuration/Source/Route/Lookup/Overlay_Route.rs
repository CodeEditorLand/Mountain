//! # LibraryMountain::Route::Lookup::Overlay_Route: overlay to preset mapping

/// Maps an overlay name onto the route it implies, or `None` for tier-only
/// overlays.
///
/// Consumes the Water-generated `Kind: "Overlay"` rows when `Water_Generated`
/// is on; falls back to `OVERLAYS` otherwise.
pub fn Fn(Overlay:&str) -> Option<Struct> {

	#[cfg(feature = "Water_Generated")]
	let Name = crate::Generated::Index::Route::ROUTES
		.iter()
		.filter(|Row| Row.Kind == "Overlay")
		.find(|Row| Row.ID.strip_prefix("Overlay/") == Some(Overlay))
		.and_then(|Row| {
			if Row.Route == "Unchanged" { None } else { Some(Row.Route) }
		})?;

	#[cfg(not(feature = "Water_Generated"))]
	let Name = Overlays::Const
		.iter()
		.find(|Row| Row.0 == Overlay)
		.and_then(|Row| Row.1)?;

	Preset::Fn(Name)
}

use Common::Domain::Route::Overlays;

use crate::Route::Record::Struct;

use super::Preset;
