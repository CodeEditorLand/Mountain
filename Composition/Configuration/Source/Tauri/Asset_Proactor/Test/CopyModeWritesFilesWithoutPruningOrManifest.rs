//! # MountainComposition::Tauri::Asset_Proactor::Test::CopyModeWritesFilesWithoutPruningOrManifest: copy mode writes files without pruning or manifest

#[tokio::test]
async fn Fn() {
	let (Root, Base) = Fixture("copy-mode");

	let Stale = Base.join("Target/frontend/stale-from-earlier.txt");

	std::fs::create_dir_all(Stale.parent().expect("parent"))
		.expect("target");

	std::fs::write(&Stale, "stale").expect("stale file");

	let Handle = Start(Options::default(), |_| {});

	let Report = Handle.Run(&Base, Mode::Copy).await.expect("copy mode");

	assert_eq!(Report.Failed, 0);

	assert!(
		Report.Embedded.is_none(),
		"Copy mode never runs the embed stage"
	);

	assert!(Report.Copied > 0);

	assert!(Stale.is_file(), "Copy mode does not prune stale files");

	assert!(
		!Base.join("Target/asset-manifest.json").exists(),
		"Copy mode does not write the manifest"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use super::Fixture::Fn as Fixture;
use crate::Tauri::Asset_Proactor::Entry::Start::Fn as Start;
use crate::Tauri::Asset_Proactor::View::Options::Struct as Options;
use crate::Tauri::Asset_Proactor::Vocabulary::Mode::Enum as Mode;
