//! # LibraryMountain::ExtensionManagement::Gallery::Options::Query_Options::Active: Active

use serde_json::{Map, Value};

use super::Struct;

impl Struct {
	/// Whether any version filter is active.
	pub(in crate::ExtensionManagement::Gallery) fn Active(&self) -> bool {
		self.Filters_Compatibility() || self.Filters_PreRelease()
	}

}
