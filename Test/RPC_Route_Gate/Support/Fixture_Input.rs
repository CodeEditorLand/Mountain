//! # LibraryMountain::Test::RPC_Route_Gate::Support::Fixture_Input: shared test helper

/// Fixture input with every condition green.
pub fn Fn<'a>(
	Dispatch:&'a [Dispatch_Row],

	Gaps:&'a [Gap],

	Surfaces:&'a [Surface_Row],
) -> Input<'a> {

	Input {
		Dispatch,

		Dispatch_Expected:Dispatch.len(),

		Gaps,

		Surfaces,

		Silent:0,
	}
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
	FixtureLookup::Struct::SupportFixtureLookup as Fixture_Lookup,
	Gap_Fn::Fn as Gap_Fn,
	Surface_Fn::Fn as Surface_Fn,
};

use Common::Notice::SurfaceDescriptor as Surface_Row;
