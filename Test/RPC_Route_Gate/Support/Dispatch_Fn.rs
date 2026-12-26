//! # LibraryMountain::Test::RPC_Route_Gate::Support::Dispatch_Fn: shared test helper

/// One synthetic dispatch row.
pub fn Fn(
	Surface:&'static str,

	Shape:&'static str,

	Method:&'static str,
) -> Dispatch_Row {

	Dispatch_Row { Surface, Shape, Method }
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
	Fixture_Input::Fn as Fixture_Input,
	FixtureLookup::Struct::Struct as Fixture_Lookup,
	Gap_Fn::Fn as Gap_Fn,
	Surface_Fn::Fn as Surface_Fn,
	Temp_Root::Fn as Temp_Root,
	Write_Route::Fn as Write_Route,
};
