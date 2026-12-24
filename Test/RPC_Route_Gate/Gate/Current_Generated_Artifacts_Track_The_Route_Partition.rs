//! # LibraryMountain::Test::RPC_Route_Gate::Gate::Current_Generated_Artifacts_Track_The_Route_Partition: Current_Generated_Artifacts_Track_The_Route_Partition

/// Proves the checked-in artifacts track the Water route partition: the
/// `Passthrough` rows the gate reports unclassified are exactly the rows the
/// route partition does not classify, and the gate passes iff that set is
/// empty.
#[test]
fn Fn() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Water = Root.join("..").join("Water").join("Target");

	let Coverage:Value = serde_json::from_str(
		&std::fs::read_to_string(Water.join("Coverage.json"))
			.expect("read Coverage.json"),
	)
	.expect("parse Coverage.json");

	let Route = Coverage.get("route").expect("route partition");

	let mut Classified:BBTreeSet<String> = BBTreeSet::new();

	for Key in ["observed", "policySkipped", "unobservable", "control"] {
		for Item in
			Route.get(Key).and_then(Value::as_array).expect("route array")
		{
			if let Some(Name) = Item.as_str() {
				Classified.insert(Name.to_string());
			}
		}
	}

	let Expected:Vec<String> = SURFACES
		.iter()
		.filter(|Row| Row.Provider == "Passthrough")
		.map(|Row| Row.Surface.to_string())
		.filter(|Surface| !Classified.contains(Surface))
		.collect();

	let Summary:Summary = Report(Root, &Water).expect("report");

	assert_eq!(Summary.Dispatch_Total, 565, "dispatch rows");

	assert_eq!(Summary.Dispatch_Resolved, 565, "resolved dispatch rows");

	assert!(Summary.Dispatch_Unresolved.is_empty(), "{Summary:?}");

	assert_eq!(Summary.Gap_Total, 3, "gap rows");

	assert_eq!(Summary.Gap_Expected, 3, "expected gap shapes");

	assert!(Summary.Gap_Missing.is_empty(), "{Summary:?}");

	assert_eq!(Summary.Passthrough_Total, 374, "Passthrough rows");

	assert_eq!(
		Summary.Passthrough_Unclassified, Expected,
		"unclassified Passthrough rows"
	);

	assert_eq!(
		Summary.Passthrough_Classified,
		374 - Expected.len(),
		"classified Passthrough rows"
	);

	assert_eq!(Summary.Silent, 0, "silent nulls in Configuration/Source");

	let Detail = Summary.Detail();

	assert!(Detail.contains("dispatch 565/565 resolved"), "{Detail}");

	assert!(Detail.contains("gaps 3/3 explicit"), "{Detail}");

	assert!(
		Detail.contains(&format!("unclassified {}", Expected.len())),
		"{Detail}"
	);

	assert!(Detail.contains("silent 0"), "{Detail}");

	if Expected.is_empty() {
		assert!(Summary.Passed(), "{Detail}");

		assert_eq!(
			Check(Root, &Water).expect("gate passes"),
			Detail,
			"Check detail equals Report detail"
		);
	} else {
		assert!(!Summary.Passed(), "{Detail}");

		let Refusal = Check(Root, &Water).expect_err("gate refuses");

		assert!(Refusal.contains("mountain_route refused"), "{Refusal}");

		assert!(
			Refusal.contains(&format!("unclassified {}", Expected.len())),
			"{Refusal}"
		);
	}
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
use crate::Support::FixtureLookup::Struct::Struct as Fixture_Lookup;
use crate::Support::Dispatch_Fn::Fn as Dispatch_Fn;
use crate::Support::Fixture_Input::Fn as Fixture_Input;
use crate::Support::Gap_Fn::Fn as Gap_Fn;
use crate::Support::Surface_Fn::Fn as Surface_Fn;
use crate::Support::Temp_Root::Fn as Temp_Root;
use crate::Support::Write_Route::Fn as Write_Route;
