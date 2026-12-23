//! # LibraryMountain::Test::SurfacePaths: VSCode surface path and identity checks
//!
//! ## Contract
//!
//! - `VSCode_Uri_Surfaces_Resolve_To_Their_Source_Files`: for each moved
//!   `SURFACE` (`parse`, `file`, `revive`, `toJSON` and `MarshalledID::URI`),
//!   `Common::Surface::Path::SourceFile(SURFACE)` equals
//!   `Configuration/Source/<SURFACE>.rs`, that source file exists, and
//!   `Common::Surface::Identity::Check(SURFACE)` returns
//!   `Ok(Common::Surface::Identity::Kind::VSCode)`.
//! - `VSCode_Utility_Surfaces_Resolve_To_Their_Source_Files`: the same checks
//!   for the moved contextkey when-clause (`ContextKeyExpr::deserialize`) and
//!   text position-offset (`PositionOffsetTransformer::getOffset`) surfaces.
//!
//! ## Limits
//!
//! - Static source-path and grammar checks only; it does not exercise the URI
//!   payload builders or the moved contextkey/text helpers.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

use std::path::Path;

use Common::Surface::Identity;
use LibraryMountain::VSCode::{
	base::common::{
		marshallingIDs::MarshalledID::URI,
		uri::URI::{file, parse, revive, toJSON},
	},
	editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset,
	platform::contextkey::common::contextkey::ContextKeyExpr::deserialize,
};

#[test]
fn VSCode_Uri_Surfaces_Resolve_To_Their_Source_Files() {
	let Surfaces = [
		parse::SURFACE,
		file::SURFACE,
		revive::SURFACE,
		toJSON::SURFACE,
		URI::SURFACE,
	];

	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	for Surface in Surfaces {
		let Relative = Common::Surface::Path::SourceFile(Surface);

		assert_eq!(
			Relative,
			format!("Configuration/Source/{Surface}.rs"),
			"source path for {Surface}"
		);

		assert!(
			Root.join(&Relative).is_file(),
			"missing source file for {Surface}"
		);

		assert_eq!(
			Identity::Check(Surface),
			Ok(Identity::Kind::VSCode),
			"surface identity for {Surface}"
		);
	}
}

#[test]
fn VSCode_Utility_Surfaces_Resolve_To_Their_Source_Files() {
	let Surfaces = [getOffset::SURFACE, deserialize::SURFACE];

	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	for Surface in Surfaces {
		let Relative = Common::Surface::Path::SourceFile(Surface);

		assert_eq!(
			Relative,
			format!("Configuration/Source/{Surface}.rs"),
			"source path for {Surface}"
		);

		assert!(
			Root.join(&Relative).is_file(),
			"missing source file for {Surface}"
		);

		assert_eq!(
			Identity::Check(Surface),
			Ok(Identity::Kind::VSCode),
			"surface identity for {Surface}"
		);
	}
}
