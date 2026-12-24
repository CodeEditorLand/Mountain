//! # LibraryMountain::Test::RouteGenerated::Generated::Generated_VineGRPC_Combinations_Are_Present: Generated_VineGRPC_Combinations_Are_Present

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

	for Row in ROUTES
		.iter()
		.filter(|Row| Row.Kind == "Combination" && Row.Transport == "VineGRPC")
	{
		Seen += 1;

		assert_eq!(Row.Shell, "Tauri", "VineGRPC combination {} shell", Row.ID);

		assert!(
			matches!(Row.Workbench, "Static" | "Bundled" | "Sky"),
			"VineGRPC combination {} workbench {}",
			Row.ID,
			Row.Workbench
		);

		assert!(
			matches!(
				Row.ExtensionHost,
				"CocoonNode" | "GroveWASM" | "WebWorker" | "None"
			),
			"VineGRPC combination {} extension host {}",
			Row.ID,
			Row.ExtensionHost
		);
	}

	assert_eq!(
		Seen, 12,
		"generated table must carry the 12 Tauri VineGRPC combinations"
	);
}
