//! # MountainComposition::Tauri::Asset_Proactor::Test::OversizedPlanIsRefusedWithoutCopying: an oversized plan is refused without copying

#[tokio::test]
async fn Fn() {
	let (Root, Base) = Fixture("bound");

	let Handle =
		Start(Options { Max_Files: 2, ..Options::default() }, |_| {});

	let Failure = Handle
		.Materialize(&Base)
		.await
		.expect_err("file bound must refuse");

	assert_eq!(Failure.Kind, Record_Kind::Failed);

	assert!(
		Failure.Message.contains("above the 2 file bound"),
		"{}",
		Failure.Message
	);

	assert!(
		!Base.join("Target/frontend/index.html").exists(),
		"nothing copied"
	);

	let View = Handle.Snapshot();

	assert_eq!(View.Counters.Jobs_Failed, 1);

	assert_eq!(View.Counters.Jobs_Completed, 0);

	assert_eq!(View.Counters.Files_Submitted, 0);

	assert_eq!(View.Counters.Files_Planned, 0);

	assert_eq!(View.Jobs_In_Flight, 0);

	let _ = std::fs::remove_dir_all(&Root);
}

use super::Fixture::Fn as Fixture;
use crate::Tauri::Asset_Proactor::Entry::Start::Fn as Start;
use crate::Tauri::Asset_Proactor::View::Options::Struct as Options;
use crate::Tauri::Asset_Proactor::Vocabulary::Record_Kind::Enum as Record_Kind;
