//! # MountainComposition::Tauri::Asset_Proactor::Test::CancelSettlesTheJobAsCancelled: cancel settles the job as cancelled

#[tokio::test]
async fn Fn() {
	let (Root, Base) = Fixture("cancel");

	let Handle = Start(Options::default(), |_| {});

	let (Start_Tx, Start_Rx) = oneshot::channel();

	let (Cancel_Tx, Cancel_Rx) = oneshot::channel();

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
		.try_send(Command::Cancel { Job: 1, Reply: Cancel_Tx })
		.expect("enqueue cancel");

	let Failure = Start_Rx
		.await
		.expect("start reply")
		.expect_err("cancel must refuse the live job");

	assert_eq!(Failure.Kind, Record_Kind::Cancelled);

	assert!(Failure.Message.contains("cancelled"), "{}", Failure.Message);

	assert!(
		Cancel_Rx.await.expect("cancel reply"),
		"the live job is cancellable"
	);

	for _ in 0..4000 {
		if Handle.Snapshot().Jobs_In_Flight == 0 {
			break;
		}

		tokio::task::yield_now().await;
	}

	let View = Handle.Snapshot();

	assert_eq!(View.Counters.Jobs_Submitted, 1);

	assert_eq!(View.Counters.Jobs_Cancelled, 1);

	assert_eq!(View.Counters.Jobs_Completed, 0);

	assert_eq!(View.Jobs_In_Flight, 0);

	assert!(
		!Base.join("Target/frontend/index.html").exists(),
		"cancelled before any copy was dispatched"
	);

	// Cancelling an unknown or finished job is a typed false.
	assert!(!Handle.Cancel(1).await.expect("cancel finished"));

	let _ = std::fs::remove_dir_all(&Root);
}

use tokio::sync::oneshot;

use super::Fixture::Fn as Fixture;
use crate::Tauri::Asset_Proactor::Entry::Start::Fn as Start;
use crate::Tauri::Asset_Proactor::Protocol::Command::Enum as Command;
use crate::Tauri::Asset_Proactor::View::Options::Struct as Options;
use crate::Tauri::Asset_Proactor::Vocabulary::{
Mode::Enum as Mode,
Record_Kind::Enum as Record_Kind,
};
