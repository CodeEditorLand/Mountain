//! # LibraryMountain::ExtensionManagement::Gallery::Options::Query_Options::Active: Active

impl OptionsQuery_Options {

	/// Whether any version filter is active.
	pub(in crate::ExtensionManagement::Gallery) fn Active(&self) -> bool {
		self.Filters_Compatibility() || self.Filters_PreRelease()
	}
}

use serde_json::{Map, Value};

use super::OptionsQuery_Options;
