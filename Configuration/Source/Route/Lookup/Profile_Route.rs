//! # LibraryMountain::Route::Lookup::Profile_Route: profile to preset mapping

/// Maps a build profile name onto its preset; `None` for an unknown profile.
///
/// Reads the authored `Common::Domain::Route::Profiles` table directly; no
/// generated route mirror is consulted.
pub fn Fn(Profile:&str) -> Option<RouteRecordRow> {

	let Name =
		Profiles::Const.iter().find(|Row| Row.0 == Profile).map(|Row| Row.1)?;

	Preset::Fn(Name)
}

use Common::Domain::Route::Profiles;

use crate::Route::Record::RouteRecordRow;

use super::Preset;
