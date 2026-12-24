//! # LibraryMountain::Test::RouteGenerated::Support::Struct_Of: shared test helper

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

/// Parses one generated row into a Mountain `Route::Record::Struct`.
///
/// Returns `Err` naming the field for an unknown dimension spelling.
pub fn Fn(Row:&Row, Name:&str) -> Result<Record::{self, Struct}, String> {
	let Shell_Value = Shell::From_Str::Fn(Row.Shell)
		.ok_or_else(|| format!("{}: unknown Shell {}", Row.ID, Row.Shell))?;

	let Workbench_Value =
		Workbench::From_Str::Fn(Row.Workbench).ok_or_else(|| {
			format!("{}: unknown Workbench {}", Row.ID, Row.Workbench)
		})?;

	let ExtensionHost_Value = match Row.ExtensionHost {
		"ExtensionHostWorker" => ExtensionHost::Enum::Enum::WebWorker,

		Other => {
			ExtensionHost::From_Str::Fn(Other).ok_or_else(|| {
				format!("{}: unknown ExtensionHost {}", Row.ID, Other)
			})?
		},
	};

	let Compile:Vec<String> = Row
		.Compile
		.split(',')
		.filter(|Item| !Item.is_empty())
		.map(str::to_string)
		.collect();

	Ok(Record::Struct {
		Route:Name.to_string(),

		Shell:Shell_Value,

		Workbench:Workbench_Value,

		ExtensionHost:ExtensionHost_Value,

		Transport:Transport::From_Str::Fn(Row.Transport).ok_or_else(|| {
			format!("{}: unknown Transport {}", Row.ID, Row.Transport)
		})?,

		Compile,
	})
}
