//! # LibraryMountain::Route::Lookup::Profile_Route: profile to preset mapping

/// Maps a build profile name onto its preset; `None` for an unknown profile.
///
/// Consumes the Water-generated `Kind: "Profile"` rows when `Water_Generated`
/// is on; falls back to `PROFILES` otherwise.
pub fn Fn(Profile:&str) -> Option<Struct> {

	#[cfg(feature = "Water_Generated")]
	let Name = crate::Generated::Index::Route::ROUTES
		.iter()
		.filter(|Row| Row.Kind == "Profile")
		.find_map(|Row| {
			Row.ID
				.strip_prefix("Profile/")
				.filter(|Each| *Each == Profile)
				.map(|_| Row.Route)
		})?;

	#[cfg(not(feature = "Water_Generated"))]
	let Name =
		Profiles::Const.iter().find(|Row| Row.0 == Profile).map(|Row| Row.1)?;

	Preset::Fn(Name)
}

use Common::Domain::Route::Profiles;

use crate::Route::Record::Struct;

use super::Preset;
