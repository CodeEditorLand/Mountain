//! # LibraryMountain::Test::RPC_Route_Gate::Support::Surface_Fn: shared test helper

/// One synthetic canonical surface row (`Common::Notice::SurfaceDescriptor`).
pub fn Fn(Surface: &'static str, Provider: &'static str) -> Surface_Row {
	Surface_Row {
		Body: Common::Surface::Descriptor::Struct {
			Kind: Common::Surface::Kind::Enum::ExtensionAPI,

			Pattern: Common::Surface::Pattern::Enum::Callback,

			Shape: String::from("Surface"),

			Member: Surface.to_string(),

			Tile: String::from("Mountain/Test"),

			Match: String::from("exact"),

			Provider: Provider.to_string(),

			RowState: String::from("ProductTile"),

			..Default::default()
		},

		..Default::default()
	}
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use LibraryMountain::{
	Generated::RPC::{Dispatch as Dispatch_Row, Gap},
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
use Common::Notice::SurfaceDescriptor as Surface_Row;

use crate::Support::{
	Dispatch_Fn::Fn as Dispatch_Fn,
	Fixture_Input::Fn as Fixture_Input,
	FixtureLookup::Struct::SupportFixtureLookup as Fixture_Lookup,
	Gap_Fn::Fn as Gap_Fn,
};
