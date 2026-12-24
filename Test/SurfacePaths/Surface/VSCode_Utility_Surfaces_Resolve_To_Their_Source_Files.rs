//! # LibraryMountain::Test::SurfacePaths::Surface::VSCode_Utility_Surfaces_Resolve_To_Their_Source_Files: VSCode_Utility_Surfaces_Resolve_To_Their_Source_Files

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
	let Surfaces = [
		getOffset::Surface::Const,
		deserialize::Surface::Const,
		GlobPatternTo::Surface::Const,
		getLanguageId::Surface::Const,
	];

	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	for Surface in Surfaces {
		let Relative = SourceFile::Fn(Surface);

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
			Check(Surface),
			Ok(Kind::VSCode),
			"surface identity for {Surface}"
		);
	}
}
