//! # LibraryMountain::Test::RouteGenerated::Generated::Generated_Grpc_Combinations_Require_RouteCocoon: Generated_Grpc_Combinations_Require_RouteCocoon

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
use crate::Support::Same_Dims::Fn as Same_Dims;
use crate::Support::Struct_Of::Fn as Struct_Of;

#[test]
fn Fn() {
	let mut Seen = 0usize;

	for Row in ROUTES.iter().filter(|Row| {
		Row.Kind == "Combination"
			&& matches!(Row.Transport, "VineGRPC" | "VineGRPCWeb")
	}) {
		let Generated = Struct_Of(Row, "Combination")
			.unwrap_or_else(|Error| panic!("{Error}"));

		assert!(
			Route::Branch::Feature::Required_Features::Fn(&Generated).contains(&"RouteCocoon"),
			"gRPC combination {} must compile RouteCocoon",
			Row.ID
		);

		Seen += 1;
	}

	assert_eq!(Seen, 36, "12 VineGRPC + 24 VineGRPCWeb combinations");
}
