//! # LibraryMountain::Test::Route::Support::Find: shared test helper

pub fn Fn<'a>(Pairs: &'a [(&str, &str)], Key: &str) -> Option<&'a str> {
	Pairs.iter().find(|Row| Row.0 == Key).map(|Row| Row.1)
}

use LibraryMountain::Route::{
	self,
	Dimension::{ExtensionHost, Shell, Transport, Workbench},
	Lookup::{self, Overlay_Route, Preset, Profile_Route},
	Resolution::{self, From_Pairs, Validate},
	URL::{self, Initial_URL, Initial_URL_With_Dev},
};
