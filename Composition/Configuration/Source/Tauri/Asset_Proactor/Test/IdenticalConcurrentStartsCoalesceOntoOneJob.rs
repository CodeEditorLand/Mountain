//! # MountainComposition::Tauri::Asset_Proactor::Test::IdenticalConcurrentStartsCoalesceOntoOneJob: identical concurrent starts coalesce onto one job

#[tokio::test]
async fn Fn() {
	let (Root, Base) = Fixture("coalesce");

	let Handle = Start(Options::default(), |_| {});

	let (First_Tx, First_Rx) = oneshot::channel();

	let (Second_Tx, Second_Rx) = oneshot::channel();

	Handle
		.Inner
		.Actor
		.try_send(Command::Start {
			Base: Base.clone(),
			Mode: Mode::Materialize,
			Reply: First_Tx,
		})
		.expect("enqueue first");

	Handle
		.Inner
		.Actor
		.try_send(Command::Start {
			Base: Base.clone(),
			Mode: Mode::Materialize,
			Reply: Second_Tx,
		})
		.expect("enqueue second");

	let First = First_Rx.await.expect("first reply").expect("first report");

	let Second =
		Second_Rx.await.expect("second reply").expect("second report");

	assert_eq!(First, Second, "both callers share one outcome");

	assert!(First.Copied > 0);

	let View = Handle.Snapshot();

	assert_eq!(View.Counters.Jobs_Submitted, 1);

	assert_eq!(View.Counters.Coalesced, 1);

	assert_eq!(View.Counters.Jobs_Completed, 1);

	assert_eq!(View.Counters.Files_Copied as usize, First.Copied);

	let _ = std::fs::remove_dir_all(&Root);
}

use tokio::sync::oneshot;

use super::Fixture::Fn as Fixture;
use crate::Tauri::Asset_Proactor::Entry::Start::Fn as Start;
use crate::Tauri::Asset_Proactor::Protocol::Command::Enum as Command;
use crate::Tauri::Asset_Proactor::View::Options::Struct as Options;
use crate::Tauri::Asset_Proactor::Vocabulary::Mode::Enum as Mode;
