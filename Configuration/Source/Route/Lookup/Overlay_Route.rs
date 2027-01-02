//! # LibraryMountain::Route::Lookup::Overlay_Route: overlay to preset mapping

/// Maps an overlay name onto the route it implies, or `None` for tier-only
/// overlays.
///
/// Reads the authored `Common::Domain::Route::Overlays` table directly; no
/// generated route mirror is consulted.
pub fn Fn(Overlay: &str) -> Option<RouteRecordRow> {
	let Name = Overlays::Const
		.iter()
 		.find(|Row| Row.Name == Overlay)
 		.and_then(|Row| Row.Preset)?;

	Preset::Fn(Name)
}

use Common::Domain::Route::Overlays;

use crate::Route::Record::RouteRecordRow;
use super::Preset;
