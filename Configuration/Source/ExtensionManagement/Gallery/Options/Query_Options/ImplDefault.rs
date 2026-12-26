//! # LibraryMountain::ExtensionManagement::Gallery::Options::Query_Options::ImplDefault: ImplDefault

impl Default for Struct {

	fn default() -> Self {
		Self {
			ProductDate:None,

			ProductVersion:String::new(),

			IncludePreRelease:true,

			Compatible:false,
		}
	}
}

use super::Struct;
