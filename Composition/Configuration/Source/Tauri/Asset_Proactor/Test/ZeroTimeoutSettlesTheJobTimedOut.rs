//! # MountainComposition::Tauri::Asset_Proactor::Test::ZeroTimeoutSettlesTheJobTimedOut: zero timeout settles the job timed out

#[tokio::test]
async fn Fn() {
	let (Root, Base) = Fixture("timeout");

	let Handle = Start(
		Options { Timeout: Duration::ZERO, ..Options::default() },
		|_| {},
	);

	let Failure = Handle
		.Materialize(&Base)
		.await
		.expect_err("zero timeout must settle TimedOut");

	assert_eq!(Failure.Kind, Record_Kind::Timed_Out);

	assert!(Failure.Message.contains("deadline"), "{}", Failure.Message);

	let View = Handle.Snapshot();

	assert_eq!(View.Counters.Jobs_Timed_Out, 1);

	assert_eq!(View.Counters.Jobs_Completed, 0);

	assert_eq!(View.Jobs_In_Flight, 0);

	let _ = std::fs::remove_dir_all(&Root);
}

use std::time::Duration;

use super::Fixture::Fn as Fixture;
use crate::Tauri::Asset_Proactor::Entry::Start::Fn as Start;
use crate::Tauri::Asset_Proactor::View::Options::Struct as Options;
use crate::Tauri::Asset_Proactor::Vocabulary::Record_Kind::Enum as Record_Kind;
