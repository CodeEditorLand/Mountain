//! # LibraryMountain::Test::RouteGenerated::Grid::Mountain_Validate_Accepts_Exactly_The_120_Valid_Grid_Combinations: Mountain_Validate_Accepts_Exactly_The_120_Valid_Grid_Combinations

#[test]
fn Fn() {
	let Valid:BTreeSet<&str> = ROUTES
		.iter()
		.filter(|Row| Row.Kind == "Combination")
		.map(|Row| Row.ID)
		.collect();

	assert_eq!(Valid.len(), 120, "generated valid combinations");

	let mut Accepted = 0usize;

	let mut Rejected = 0usize;

	for Shell_Text in ["Tauri", "Browser", "Node", "Electron"] {
		for Workbench_Text in
			["Server", "Static", "Bundled", "Sky", "Desktop", "None"]
		{
			for ExtensionHost_Text in
				["ServerNode", "CocoonNode", "GroveWASM", "WebWorker", "None"]
			{
				for Transport_Text in [
					"ServerWS",
					"TauriIPC",
					"TauriChannel",
					"TauriEvents",
					"WebSocketDirect",
					"VineGRPC",
					"VineGRPCWeb",
					"ElectronIPC",
					"None",
				] {
					let ID = format!(
						"Combination/{Shell_Text}/{Workbench_Text}/{ExtensionHost_Text}/{Transport_Text}"
					);

					let Generated = Record::Struct {
						Route:"Combination".to_string(),

						Shell:Shell::From_Str::Fn(Shell_Text).expect("shell"),

						Workbench:Workbench::From_Str::Fn(Workbench_Text)
							.expect("workbench"),

						ExtensionHost:ExtensionHost::From_Str::Fn(
							ExtensionHost_Text,
						)
						.expect("extension host"),

						Transport:Transport::From_Str::Fn(Transport_Text)
							.expect("transport"),

						Compile:Compile_For(
							Workbench_Text,
							ExtensionHost_Text,
							Transport_Text,
						),
					};

					if Valid.contains(ID.as_str()) {
						assert_eq!(
							Resolution::Validate::Fn(&Generated),
							Ok(()),
							"valid grid combination {ID} must be accepted"
						);

						Accepted += 1;
					} else {
						assert!(
							Resolution::Validate::Fn(&Generated).is_err(),
							"invalid grid combination {ID} must be refused"
						);

						Rejected += 1;
					}
				}
			}
		}
	}

	assert_eq!(Accepted, 120, "accepted grid combinations");

	assert_eq!(Rejected, 960, "rejected grid combinations");

	use std::collections::BTreeSet;
}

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
