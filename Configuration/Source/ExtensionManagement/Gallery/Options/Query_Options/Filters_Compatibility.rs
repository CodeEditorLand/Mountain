//! # LibraryMountain::ExtensionManagement::Gallery::Options::Query_Options::Filters_Compatibility: Filters_Compatibility

impl OptionsQuery_Options {

	/// Whether `engines.vscode` filtering is active.
	pub(in crate::ExtensionManagement::Gallery) fn Filters_Compatibility(
		&self,
	) -> bool {
		self.Compatible && !self.ProductVersion.trim().is_empty()
	}
}

use serde_json::{Map, Value};

use super::OptionsQuery_Options;
