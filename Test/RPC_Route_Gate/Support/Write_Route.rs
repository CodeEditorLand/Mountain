//! # LibraryMountain::Test::RPC_Route_Gate::Support::Write_Route: shared test helper

/// Writes a minimal Water `Coverage.json` route partition.
pub fn Fn(WaterDir:&Path, Classified:&[&str], Gap:&[&str]) {
	std::fs::create_dir_all(WaterDir).expect("create water dir");

	std::fs::write(
		WaterDir.join("Coverage.json"),
		serde_json::to_string(&json!({
			"route": {
				"control": [],
				"gap": Gap,
				"observed": Classified,
				"policySkipped": [],
				"unobservable": [],
			}
		}))
		.expect("route JSON"),
	)
	.expect("write route partition");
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
