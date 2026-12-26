//! # LibraryMountain::ExtensionManagement::Gallery::Options::Query_Options::Filters_PreRelease: Filters_PreRelease

impl Struct {

	/// Whether pre-release versions are excluded.
	pub(in crate::ExtensionManagement::Gallery) fn Filters_PreRelease(
		&self,
	) -> bool {
		!self.IncludePreRelease
	}
}

use serde_json::{Map, Value};

use super::Struct;
