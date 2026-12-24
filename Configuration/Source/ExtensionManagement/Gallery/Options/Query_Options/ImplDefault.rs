//! # LibraryMountain::ExtensionManagement::Gallery::Options::Query_Options::ImplDefault: ImplDefault

use super::Struct;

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
