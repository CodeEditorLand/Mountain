//! # LibraryMountain::Test::RPC_Route_Gate::Gate::Current_Generated_Artifacts_Pass_The_Route_Gate: Current_Generated_Artifacts_Pass_The_Route_Gate

/// Proves the checked-in Maintain Codegen Protocol and Surface tables pass the
/// route gate: every dispatch row resolves, all 3 expected gap shapes are
/// explicit, the Maintain surface table declares 375 `Passthrough` rows, and
/// `Silent == 0`.
#[test]
fn Fn() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Summary:Summary = Report(Root).expect("report");

	assert_eq!(Summary.Dispatch_Total, 565, "dispatch rows");

	assert_eq!(Summary.Dispatch_Resolved, 565, "resolved dispatch rows");

	assert!(Summary.Dispatch_Unresolved.is_empty(), "{Summary:?}");

	assert_eq!(Summary.Gap_Total, 3, "gap rows");

	assert_eq!(Summary.Gap_Expected, 3, "expected gap shapes");

	assert!(Summary.Gap_Missing.is_empty(), "{Summary:?}");

	assert_eq!(Summary.Passthrough_Total, 375, "Passthrough rows");

	assert_eq!(
		Summary.Passthrough_Total,
		SURFACES
			.iter()
			.filter(|Row| Row.Provider == "Passthrough")
			.count(),
		"Passthrough rows match the Maintain Codegen Surface table"
	);

	assert_eq!(Summary.Silent, 0, "silent nulls in Configuration/Source");

	let Detail = Summary.Detail();

	assert!(Detail.contains("dispatch 565/565 resolved"), "{Detail}");

	assert!(Detail.contains("gaps 3/3 explicit"), "{Detail}");

	assert!(Detail.contains("passthrough 375"), "{Detail}");

	assert!(Detail.contains("silent 0"), "{Detail}");

	assert!(Summary.Passed(), "{Detail}");

	assert_eq!(
		Check(Root).expect("gate passes"),
		Detail,
		"Check detail equals Report detail"
	);
}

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

use crate::Support::{
	Dispatch_Fn::Fn as Dispatch_Fn,
	Fixture_Input::Fn as Fixture_Input,
	FixtureLookup::Struct::Struct as Fixture_Lookup,
	Gap_Fn::Fn as Gap_Fn,
	Surface_Fn::Fn as Surface_Fn,
};
