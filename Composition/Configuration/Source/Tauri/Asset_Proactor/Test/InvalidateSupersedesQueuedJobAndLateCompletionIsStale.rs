//! # MountainComposition::Tauri::Asset_Proactor::Test::InvalidateSupersedesQueuedJobAndLateCompletionIsStale: invalidate supersedes a queued job and a late completion is stale

#[tokio::test]
async fn Fn() {
	let (Root, Base) = Fixture("stale");

	let Handle = Start(Options::default(), |_| {});

	let (Start_Tx, Start_Rx) = oneshot::channel();

	let (Invalidate_Tx, Invalidate_Rx) = oneshot::channel();

	// Queue both commands before the actor runs: on the current-thread
	// test runtime it drains them in one batch, so Invalidate supersedes
	// the admitted job before its plan operation can settle.
	Handle
		.Inner
		.Actor
		.try_send(Command::Start {
			Base: Base.clone(),
			Mode: Mode::Materialize,
			Reply: Start_Tx,
		})
		.expect("enqueue start");

	Handle
		.Inner
		.Actor
		.try_send(Command::Invalidate { Reply: Invalidate_Tx })
		.expect("enqueue invalidate");

	let Failure = Start_Rx
		.await
		.expect("start reply")
		.expect_err("invalidate must supersede the live job");

	assert_eq!(Failure.Kind, Record_Kind::Invalidated);

	assert!(Failure.Message.contains("superseded"), "{}", Failure.Message);

	assert_eq!(Invalidate_Rx.await.expect("invalidate reply"), 1);

	// The already-admitted plan operation settles later; its completion
	// must be rejected as stale instead of applied to the new generation.
	for _ in 0..4000 {
		if Handle.Snapshot().Counters.Stale >= 1 {
			break;
		}

		tokio::task::yield_now().await;
	}

	let View = Handle.Snapshot();

	assert_eq!(View.Generation, 1);

	assert_eq!(View.Counters.Jobs_Submitted, 1);

	assert_eq!(View.Counters.Jobs_Invalidated, 1);

	assert_eq!(View.Counters.Stale, 1);

	assert_eq!(View.Counters.Jobs_Completed, 0);

	assert_eq!(View.Jobs_In_Flight, 0);

	assert_eq!(View.Files_In_Flight, 0);

	assert!(
		View.Job_Ledger
			.iter()
			.any(|Each| Each.Outcome == Record_Kind::Invalidated)
	);

	assert!(
		View.Ledger
			.iter()
			.any(|Each| Each.Outcome == File_Outcome_Kind::Stale)
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use tokio::sync::oneshot;

use super::Fixture::Fn as Fixture;
use crate::Tauri::Asset_Proactor::Entry::Start::Fn as Start;
use crate::Tauri::Asset_Proactor::Protocol::Command::Enum as Command;
use crate::Tauri::Asset_Proactor::View::Options::Struct as Options;
use crate::Tauri::Asset_Proactor::Vocabulary::{
File_Outcome_Kind::Enum as File_Outcome_Kind,
Mode::Enum as Mode,
Record_Kind::Enum as Record_Kind,
};
