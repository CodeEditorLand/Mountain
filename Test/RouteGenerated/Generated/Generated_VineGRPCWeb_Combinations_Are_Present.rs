//! # LibraryMountain::Test::RouteGenerated::Generated::Generated_VineGRPCWeb_Combinations_Are_Present: Generated_VineGRPCWeb_Combinations_Are_Present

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

	let mut Tauri = 0usize;

	let mut Browser = 0usize;

	for Row in ROUTES.iter().filter(|Row| {
		Row.Kind == "Combination" && Row.Transport == "VineGRPCWeb"
	}) {
		Seen += 1;

		match Row.Shell {
			"Tauri" => Tauri += 1,

			"Browser" => Browser += 1,

			Other => panic!("VineGRPCWeb combination {} shell {Other}", Row.ID),
		}

		assert!(
			matches!(Row.Workbench, "Static" | "Bundled" | "Sky"),
			"VineGRPCWeb combination {} workbench {}",
			Row.ID,
			Row.Workbench
		);

		assert!(
			matches!(
				Row.ExtensionHost,
				"CocoonNode" | "GroveWASM" | "WebWorker" | "None"
			),
			"VineGRPCWeb combination {} extension host {}",
			Row.ID,
			Row.ExtensionHost
		);
	}

	assert_eq!(
		Seen, 24,
		"generated table must carry 24 VineGRPCWeb combinations"
	);

	assert_eq!(Tauri, 12, "12 Tauri VineGRPCWeb combinations");

	assert_eq!(Browser, 12, "12 Browser VineGRPCWeb combinations");
}
