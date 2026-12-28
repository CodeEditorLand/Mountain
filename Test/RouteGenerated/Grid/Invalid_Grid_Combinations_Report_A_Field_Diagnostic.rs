//! # LibraryMountain::Test::RouteGenerated::Grid::Invalid_Grid_Combinations_Report_A_Field_Diagnostic: Invalid_Grid_Combinations_Report_A_Field_Diagnostic
//!
//! ## Contract
//!
//! - Every grid combination absent from the generated valid table MUST be
//!   refused by `Route::Resolution::Validate::Fn` with a diagnostic that starts
//!   with `Invalid_Route: ` and names the offending dimension field (`Shell=`,
//!   `Workbench=`, `ExtensionHost=`, `Transport=` or `Compile=`).
//!
//! ## Limits
//!
//! - Pins the diagnostic prefix and field name only; the reason text stays
//!   owned by `Validate`.

#[test]
fn Fn() {

	let Valid:BTreeSet<&str> = ROUTES
		.iter()
		.filter(|Row| Row.Kind == "Combination")
		.map(|Row| Row.ID)
		.collect();

	let mut Checked = 0usize;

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

					"VinegRPC",

					"VinegRPCWeb",

					"ElectronIPC",

					"None",
				] {
					let ID = format!(
						"Combination/{Shell_Text}/{Workbench_Text}/{ExtensionHost_Text}/{Transport_Text}"
					);

					if Valid.contains(ID.as_str()) {
						continue;
					}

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

					let Error = Resolution::Validate::Fn(&Generated)
						.expect_err("invalid grid combination must be refused");

					assert!(
						Error.starts_with("Invalid_Route: "),

						"{ID}: diagnostic must start with `Invalid_Route: `: {Error}"
					);

					assert!(
						[
							"Shell=",

							"Workbench=",

							"ExtensionHost=",

							"Transport=",

							"Compile=",
						]
						.iter()
						.any(|Field| Error.contains(Field)),

						"{ID}: diagnostic must name the offending field: {Error}"
					);

					Checked += 1;
				}
			}
		}
	}

	assert_eq!(Checked, 960, "checked invalid grid combinations");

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
