//! # LibraryMountain::Test::RPC_Route_Gate::Gate::Route_Gate_Fails_On_Missing_Gap_Shape: Route_Gate_Fails_On_Missing_Gap_Shape

/// Proves a missing expected gap shape fails and is named.
#[test]
fn Fn() {
	let Dispatch = [Dispatch_Fn(
		"ExtHostRPC/MainThreadAlphaShape/$a",
		"MainThreadAlphaShape",
		"$a",
	)];

	let Gaps = Gap_Fn();

	let Gaps:Vec<Gap> = Gaps
		.into_iter()
		.filter(|Row| Row.Shape != "MainThreadThemingShape")
		.collect();

	let Surfaces = [Surface_Fn("VSCodeAPI/alpha", "Native")];

	let Input = Fixture_Input(&Dispatch, &Gaps, &Surfaces);

	let Summary = Evaluate(
		&Input,
		&Fixture_Lookup {
			Resolve_Dispatch:true,
			Resolve_Gap:true,
			Fail_Surface:None,
		},
	);

	assert!(!Summary.Passed());

	assert_eq!(Summary.Gap_Missing, vec!["ExtHostRPC/MainThreadThemingShape"]);

	assert!(Summary.Detail().contains("missing 1"), "{}", Summary.Detail());
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use LibraryMountain::{
	Generated::{
		Index::Surfaces::{Row as Surface_Row, SURFACES},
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
