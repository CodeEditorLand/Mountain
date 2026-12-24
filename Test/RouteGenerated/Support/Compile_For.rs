//! # LibraryMountain::Test::RouteGenerated::Support::Compile_For: shared test helper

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
use crate::Support::Derived_Overlays::Fn as Derived_Overlays;
use crate::Support::Derived_Profiles::Fn as Derived_Profiles;
use crate::Support::Same_Dims::Fn as Same_Dims;
use crate::Support::Struct_Of::Fn as Struct_Of;

/// The Water combination grid's compile flavours (same rule as
/// `Water/Policy/Source/RouteRecord.rs` `Compile_For`).
pub fn Fn(
	Workbench:&str,

	ExtensionHost:&str,

	Transport:&str,
) -> Vec<String> {
	let Text = match Workbench {
		"Server" => "Server",

		"Desktop" => "Desktop",

		"None" => {
			if ExtensionHost == "WebWorker" {
				"Static,ExtensionHostWorker"
			} else {
				"ExtensionHost"
			}
		},

		"Static" | "Bundled" | "Sky" => {
			if ExtensionHost == "None" {
				"Static"
			} else if ExtensionHost == "WebWorker" {
				"Static,ExtensionHostWorker"
			} else if ExtensionHost == "ServerNode" {
				"Server"
			} else if Transport == "TauriChannel" {
				"IPC"
			} else {
				"Static,ExtensionHost"
			}
		},

		_ => "Static",
	};

	Text.split(',')
		.filter(|Item| !Item.is_empty())
		.map(str::to_string)
		.collect()
}
