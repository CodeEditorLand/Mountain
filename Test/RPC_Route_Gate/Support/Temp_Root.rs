//! # LibraryMountain::Test::RPC_Route_Gate::Support::Temp_Root: shared test helper

/// Builds a temporary root unique to `Name`.
pub fn Fn(Name:&str) -> PathBuf {

	let Root = std::env::temp_dir()
		.join(format!("MountainRouteGate-{}-{Name}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	Root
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
	Write_Route::Fn as Write_Route,
};
