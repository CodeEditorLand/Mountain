//! # LibraryMountain::Test::RPC_Route_Gate::Gate::Route_Gate_Passes_When_All_Passthrough_Rows_Are_Classified: Route_Gate_Passes_When_All_Passthrough_Rows_Are_Classified

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use serde_json::{Value, json};
use LibraryMountain::{
	Generated::{
		Index::Surfaces::{Row as Surface_Row, SURFACES},
		RPC::{Dispatch as Dispatch_Row, Gap},
	},
	RPC::Gate::{
		Contract::{
			ExpectedGaps::Const as EXPECTED_GAPS,
			Input::Struct as Input,
			Lookup::Trait as Lookup,
			Summary::Struct as Summary,
		},
		Reporting::{Check::Fn as Check, Report::Fn as Report},
		Verification::Evaluate::Fn as Evaluate,
	},
};
use crate::Support::FixtureLookup::Struct::Struct as Fixture_Lookup;
use crate::Support::Dispatch_Fn::Fn as Dispatch_Fn;
use crate::Support::Fixture_Input::Fn as Fixture_Input;
use crate::Support::Gap_Fn::Fn as Gap_Fn;
use crate::Support::Surface_Fn::Fn as Surface_Fn;
use crate::Support::Temp_Root::Fn as Temp_Root;
use crate::Support::Write_Route::Fn as Write_Route;

/// Proves the production gate passes over the real generated tables once the
/// Water route partition classifies every `Passthrough` row.
#[test]
fn Fn() {
	let Root = Temp_Root("pass");

	let Water = Temp_Root("pass-water");

	let Configuration = Root.join("Configuration");

	let Dispatch_Dir =
		Configuration.join("Source").join("IPC").join("WindServiceHandlers");

	std::fs::create_dir_all(&Dispatch_Dir).expect("create temp dispatch dir");

	std::fs::copy(
		&Path::new(env!("CARGO_MANIFEST_DIR"))
			.join("Configuration")
			.join("Source")
			.join("IPC")
			.join("WindServiceHandlers")
			.join("DispatchMatch.rs"),
		Dispatch_Dir.join("DispatchMatch.rs"),
	)
	.expect("copy DispatchMatch.rs");

	let Classified:Vec<&str> = SURFACES
		.iter()
		.filter(|Row| Row.Provider == "Passthrough")
		.map(|Row| Row.Surface)
		.collect();

	let Count = Classified.len();

	Write_Route(&Water, &Classified, &[]);

	let Summary = Report(&Root, &Water).expect("report");

	assert!(Summary.Passed(), "{}", Summary.Detail());

	assert_eq!(Summary.Dispatch_Total, 565);

	assert_eq!(Summary.Dispatch_Resolved, 565);

	assert_eq!(Summary.Gap_Total, 3);

	assert_eq!(Summary.Passthrough_Total, Count);

	assert_eq!(Summary.Passthrough_Classified, Count);

	assert_eq!(Summary.Silent, 0);

	let Detail = Check(&Root, &Water).expect("gate passes");

	assert!(Detail.contains("dispatch 565/565 resolved"), "{Detail}");

	assert!(Detail.contains("gaps 3/3 explicit"), "{Detail}");

	let _ = std::fs::remove_dir_all(&Root);

	let _ = std::fs::remove_dir_all(&Water);
}
