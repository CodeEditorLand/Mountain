//! # LibraryMountain::Test::RPC_Route_Gate::Support::Gap_Fn: shared test helper

/// The 3 expected explicit gap rows.
pub fn Fn() -> Vec<Gap> {
	EXPECTED_GAPS
		.iter()
		.map(|&(Surface, Shape)| {
			Gap { Surface, Shape, Reason:"EmptyShapeMethods" }
		})
		.collect()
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
	Surface_Fn::Fn as Surface_Fn,
};
