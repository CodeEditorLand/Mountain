//! # LibraryMountain::Test::SurfacePaths::Surface::Derived_ModuleTrees_Match_Their_Source_Files: Derived_ModuleTrees_Match_Their_Source_Files

use std::path::Path;

use Common::Surface::Identity::{
	Classify::Check::Fn as Check,
	Kind::Enum as Kind,
};
use Common::Surface::Path::Build::SourceFile;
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
fn Fn() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	for Surface in LibraryMountain::VSCodeAPI::Implemented
		.iter()
		.chain(LibraryMountain::ExtHostRPC::Implemented.iter())
		.chain(LibraryMountain::VSCode::Implemented.iter())
	{
		let Relative = SourceFile::Fn(Surface);

		assert!(
			Root.join(&Relative).is_file(),
			"derived module `{Surface}` has no source file"
		);

		assert!(
			Check(Surface).is_ok(),
			"derived module `{Surface}` is not a valid surface id"
		);
	}

	for Surface in LibraryMountain::VSCodeAPI::Missing
		.iter()
		.chain(LibraryMountain::ExtHostRPC::Missing.iter())
	{
		let Relative = SourceFile::Fn(Surface);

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
