//! # LibraryMountain::Test::RouteGenerated::Support::Same_Dims: shared test helper

use LibraryMountain::{
	Generated::Index::Route::{COUNT, INVARIANTS, ROUTES, Row},
	Route::{
		self,
		Dimension::{ExtensionHost, Shell, Transport, Workbench},
		Lookup::{self, Overlay_Route, Preset, Profile_Route},
		Record::{self, Struct},
		Resolution::{self, Validate},
	},
};
use crate::Support::Compile_For::Fn as Compile_For;
use crate::Support::Derived_Overlays::Fn as Derived_Overlays;
use crate::Support::Derived_Profiles::Fn as Derived_Profiles;
use crate::Support::Struct_Of::Fn as Struct_Of;

/// Whether two records carry the same dimensions.
pub fn Fn(Left:&Record::{self, Struct}, Right:&Record::Struct) -> bool {
	Left.Shell == Right.Shell
		&& Left.Workbench == Right.Workbench
		&& Left.ExtensionHost == Right.ExtensionHost
		&& Left.Transport == Right.Transport
		&& Left.Compile == Right.Compile
}
