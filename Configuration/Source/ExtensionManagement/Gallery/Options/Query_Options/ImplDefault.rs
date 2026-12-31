//! # LibraryMountain::ExtensionManagement::Gallery::Options::Query_Options::ImplDefault: ImplDefault

impl Default for OptionsQuery_Options {
	fn default() -> Self {
		Self {
			ProductDate:None,

			ProductVersion:String::new(),

			IncludePreRelease:true,

			Compatible:false,
		}
	}
}

use super::OptionsQuery_Options;
