//! # LibraryMountain::Test::SurfacePaths: VSCode surface path and identity checks
//!
//! ## Contract
//!
//! - `VSCode_Uri_Surfaces_Resolve_To_Their_Source_Files`: for each moved
//!   `SURFACE` (`parse`, `file`, `revive`, `toJSON`, `percentDecode`, `from`
//!   and `MarshalledID::URI`), `Common::Surface::Path::SourceFile(SURFACE)`
//!   equals `Configuration/Source/<SURFACE>.rs`, that source file exists, and
//!   `Common::Surface::Identity::Check(SURFACE)` returns
//!   `Ok(Common::Surface::Identity::Kind::VSCode)`.
//! - `VSCode_Utility_Surfaces_Resolve_To_Their_Source_Files`: the same checks
//!   for the moved contextkey when-clause (`ContextKeyExpr::deserialize`), text
//!   position-offset (`PositionOffsetTransformer::getOffset`), glob-pattern
//!   wire extraction (`GlobPattern::to`) and language-id extension map
//!   (`LanguageDetectionService::getLanguageId`) surfaces.
//! - `Derived_ModuleTrees_Match_Their_Source_Files`: every surface in the
//!   compile-time `Implemented` lists of `VSCodeAPI`, `ExtHostRPC` and `VSCode`
//!   (derived by `Grammar::ModuleTree!`) resolves to an existing Source file
//!   and passes `Identity::Check`; every surface in `VSCodeAPI::Missing` and
//!   `ExtHostRPC::Missing` has no Source file, and `VSCode::Missing` is empty.
//!
//! ## Limits
//!
//! - Static source-path and grammar checks only; it does not exercise the URI
//!   payload builders, URI percent-decoding/wire parsing, GlobPattern wire
//!   extraction, the language-id extension map, or the moved contextkey/text
//!   helpers.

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
		uri::URI::{file, from, parse, percentDecode, revive, toJSON},
	},
	editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset,
	platform::contextkey::common::contextkey::ContextKeyExpr::deserialize,
	workbench::{
		api::common::extHostTypeConverters::GlobPattern::to as GlobPatternTo,
		services::languageDetection::browser::languageDetectionWorkerServiceImpl::LanguageDetectionService::getLanguageId,
	},
};

#[test]
fn VSCode_Uri_Surfaces_Resolve_To_Their_Source_Files() {
	let Surfaces = [
		parse::SURFACE,
		file::SURFACE,
		revive::SURFACE,
		toJSON::SURFACE,
		percentDecode::SURFACE,
		from::SURFACE,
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
	let Surfaces = [
		getOffset::SURFACE,
		deserialize::SURFACE,
		GlobPatternTo::SURFACE,
		getLanguageId::SURFACE,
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
fn Derived_ModuleTrees_Match_Their_Source_Files() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	for Surface in LibraryMountain::VSCodeAPI::Implemented
		.iter()
		.chain(LibraryMountain::ExtHostRPC::Implemented.iter())
		.chain(LibraryMountain::VSCode::Implemented.iter())
	{
		let Relative = Common::Surface::Path::SourceFile(Surface);

		assert!(
			Root.join(&Relative).is_file(),
			"derived module `{Surface}` has no source file"
		);

		assert!(
			Identity::Check(Surface).is_ok(),
			"derived module `{Surface}` is not a valid surface id"
		);
	}

	for Surface in LibraryMountain::VSCodeAPI::Missing
		.iter()
		.chain(LibraryMountain::ExtHostRPC::Missing.iter())
	{
		let Relative = Common::Surface::Path::SourceFile(Surface);

		assert!(
			!Root.join(&Relative).is_file(),
			"surface `{Surface}` is in Missing but has a source file"
		);
	}

	assert!(
		LibraryMountain::VSCode::Missing.is_empty(),
		"VSCode has no Water table; its Missing list must be empty"
	);
}
