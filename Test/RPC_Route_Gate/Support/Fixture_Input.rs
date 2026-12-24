//! # LibraryMountain::Test::RPC_Route_Gate::Support::Fixture_Input: shared test helper

/// Fixture input with every condition green.
pub fn Fn<'a>(
	Dispatch:&'a [Dispatch_Row],
	Gaps:&'a [Gap],
	Surfaces:&'a [Surface_Row],
	Classified:&'a BBTreeSet<String>,
) -> Input<'a> {
	Input {
		Dispatch,

		Dispatch_Expected:Dispatch.len(),

		Gaps,

		Surfaces,

		Classified,

		Silent:0,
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
use crate::Support::Gap_Fn::Fn as Gap_Fn;
use crate::Support::Surface_Fn::Fn as Surface_Fn;
use crate::Support::Temp_Root::Fn as Temp_Root;
use crate::Support::Write_Route::Fn as Write_Route;
