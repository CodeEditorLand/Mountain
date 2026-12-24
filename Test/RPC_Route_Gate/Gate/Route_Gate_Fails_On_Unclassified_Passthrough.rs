//! # LibraryMountain::Test::RPC_Route_Gate::Gate::Route_Gate_Fails_On_Unclassified_Passthrough: Route_Gate_Fails_On_Unclassified_Passthrough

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

/// Proves unclassified `Passthrough` rows fail with the exact count.
#[test]
fn Fn() {
	let Dispatch = [Dispatch_Fn(
		"ExtHostRPC/MainThreadAlphaShape/$a",
		"MainThreadAlphaShape",
		"$a",
	)];

	let Gaps = Gap_Fn();

	let Surfaces = [
		Surface_Fn("VSCodeAPI/alpha", "Passthrough"),
		Surface_Fn("VSCodeAPI/beta", "Passthrough"),
	];

	let mut Classified = BBTreeSet::new();

	Classified.insert("VSCodeAPI/alpha".to_string());

	let Input = Fixture_Input(&Dispatch, &Gaps, &Surfaces, &Classified);

	let Summary = Evaluate(
		&Input,
		&Fixture_Lookup {
			Resolve_Dispatch:true,
			Resolve_Gap:true,
			Fail_Surface:None,
		},
	);

	assert!(!Summary.Passed());

	assert_eq!(Summary.Passthrough_Total, 2);

	assert_eq!(Summary.Passthrough_Classified, 1);

	assert_eq!(Summary.Passthrough_Unclassified, vec!["VSCodeAPI/beta"]);

	assert!(
		Summary.Detail().contains("unclassified 1"),
		"{}",
		Summary.Detail()
	);
}
