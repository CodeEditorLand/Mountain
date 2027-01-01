//! # LibraryMountain::Test::RPC_Route_Gate::Gate::Current_Generated_Artifacts_Pass_The_Route_Gate: Current_Generated_Artifacts_Pass_The_Route_Gate

/// Proves the checked-in Maintain Codegen Protocol and Surface tables pass the
/// route gate: every dispatch row resolves (resolved == total), every expected
/// gap shape is explicit, the canonical `SurfaceDescriptor` `Surface` family
/// declares the same `Passthrough` rows the gate counted, and `Silent == 0`.
#[test]
fn Fn() {

	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Summary:Summary = Report(Root).expect("report");

	assert!(Summary.Dispatch_Total > 0, "dispatch rows");

	assert_eq!(
		Summary.Dispatch_Resolved,

		Summary.Dispatch_Total,

		"resolved dispatch rows"
	);

	assert!(Summary.Dispatch_Unresolved.is_empty(), "{Summary:?}");

	assert!(Summary.Gap_Total > 0, "gap rows");

	assert_eq!(Summary.Gap_Expected, Summary.Gap_Total, "expected gap shapes");

	assert!(Summary.Gap_Missing.is_empty(), "{Summary:?}");

	assert_eq!(
		Summary.Gap_Recorded,

		Summary.Gap_Total,

		"every recorded RPC gap row is reported"
	);

	assert!(Summary.Passthrough_Total > 0, "Passthrough rows");

	assert_eq!(
		Summary.Passthrough_Total,

		LibraryMountain::Surface::Projection::Surfaces::Rows()
			.iter()
			.filter(|Row| Row.Body.Provider == "Passthrough")
			.count(),

		"Passthrough rows match the canonical SurfaceDescriptor Surface family "
	);

	assert_eq!(Summary.Silent, 0, "silent nulls in Configuration/Source");

	let Detail = Summary.Detail();

	assert!(
		Detail.contains(&format!(
			"dispatch {}/{} resolved",

			Summary.Dispatch_Resolved,

			Summary.Dispatch_Total
		)),

		"{Detail}"
	);

	assert!(
		Detail.contains(&format!(
			"gaps {}/{} explicit",

			Summary.Gap_Expected,

			Summary.Gap_Total
		)),

		"{Detail}"
	);

	assert!(
		Detail.contains(&format!("passthrough {}", Summary.Passthrough_Total)),

		"{Detail}"
	);

	assert!(Detail.contains("silent 0"), "{Detail}");

	assert!(Summary.Passed(), "{Detail}");

	assert_eq!(
		Check(Root).expect("gate passes"),

		Detail,

		"Check detail equals Report detail"
	);
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use LibraryMountain::{
	Generated::{
		RPC::{Dispatch as Dispatch_Row, Gap},
	},
	RPC::Gate::{
		Contract::{
			ExpectedGaps::Const as EXPECTED_GAPS,
			Input::ContractInputRow as Input,
			Lookup::ContractLookup as Lookup,
			Summary::ContractSummaryRow as Summary,
		},
		Reporting::{Check::Fn as Check, Report::Fn as Report},
		Verification::Evaluate::Fn as Evaluate,
	},
};

use crate::Support::{
	Dispatch_Fn::Fn as Dispatch_Fn,
	Fixture_Input::Fn as Fixture_Input,
	FixtureLookup::Struct::SupportFixtureLookup as Fixture_Lookup,
	Gap_Fn::Fn as Gap_Fn,
	Surface_Fn::Fn as Surface_Fn,
};
