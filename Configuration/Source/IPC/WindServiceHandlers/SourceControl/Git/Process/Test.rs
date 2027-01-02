//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Test: deterministic actor tests
//!
//! ## Contract
//!
//! - Compiled only with `test` + the opt-in `ReactorGitProcess` feature, so a
//!   normal `cargo test` run never builds or executes them.
//! - Every test drives an isolated `Handle::With_Limits` actor through the
//!   typed command API (`Begin`, `Started`, `Complete`, `Cancel`,
//!   `Cancel_Token`, `Snapshot`, `Shutdown`); no real `git` process is spawned
//!   and no wall-clock sleep is used.
//!
//! ## Limits
//!
//! - The `Execute` worker (spawn/wait/select/timeout) is not exercised here; it
//!   needs a real subprocess and is verified by the gated build and live run
//!   described in the report.

/// One slot and one queue position: deterministic queue-bound tests.
fn Tiny() -> Limits {
	Limits {
		MaxInFlight: 1,

		MaxQueue: 1,

		MaxLedger: 16,

		CommandCapacity: 32,

		..Limits::default()
	}
}

/// Admits `Token` and returns its `(generation, cancellation receiver)`.
async fn Admit(
	Handle: &Handle,

	Token: u64,

	OperationID: &str,
) -> (u64, tokio::sync::oneshot::Receiver<()>) {
	match Handle.Begin(Token, OperationID, Some("/repo")).await {
		Some(BeginOutcome::Admitted { Generation, Cancel, .. }) => {
			(Generation, Cancel)
		},

		_ => panic!("expected admission for token {}", Token),
	}
}

/// The actor tracks admission, PID registration and exactly-once settlement.
#[tokio::test]
async fn Admits_Starts_And_Completes_With_Generation() {
	let Handle = Handle::With_Limits(Tiny());

	let (Generation, Cancel) = Admit(&Handle, 1, "git:test:one").await;

	assert_eq!(Generation, 1);

	assert_eq!(
		Handle.Started(1, Generation, 4242).await,
		Some(StartedOutcome::Recorded)
	);

	assert_eq!(Handle.Read(|Status| Status.InFlight), 1);

	assert_eq!(Handle.Read(|Status| Status.Queued), 0);

	assert_eq!(Handle.Read(|Status| Status.Entries[0].PID), Some(4242));

	assert_eq!(
		Handle.Read(|Status| Status.Entries[0].State),
		EntryState::Running
	);

	assert_eq!(
		Handle
			.Complete(1, Generation, WorkerOutcome::Exited { ExitCode: 0 })
			.await,
		Some(CompleteOutcome::Applied {
			Token: 1,

			Generation,

			Terminal: TerminalOutcome::Finished { ExitCode: 0 },
		})
	);

	let Status = Handle.Snapshot_Status();

	assert_eq!(Status.InFlight, 0);

	assert!(Status.Entries.is_empty());

	assert_eq!(Status.Metrics.Submitted, 1);

	assert_eq!(Status.Metrics.Admitted, 1);

	assert_eq!(Status.Metrics.Started, 1);

	assert_eq!(Status.Metrics.Completed, 1);

	assert_eq!(Status.Metrics.Finished, 1);

	assert_eq!(Status.Metrics.StaleCompletions, 0);

	// The entry (and its cancellation sender) was dropped on settlement.
	assert!(Cancel.await.is_err());
}

/// The queue is bounded, FIFO and promoted when a slot frees.
#[tokio::test]
async fn Queue_Is_Bounded_Fifo_And_Promoted_On_Completion() {
	let Handle = Handle::With_Limits(Tiny());

	let (FirstGeneration, _FirstCancel) =
		Admit(&Handle, 1, "git:q:first").await;

	let Pending = Handle
		.Begin_With_Reply(2, "git:q:second", None)
		.await
		.expect("actor available");

	// The actor has already processed `Begin(2)` into the queue, so the next
	// `Begin` observes the full queue deterministically.
	let Third = Handle.Begin(3, "git:q:third", None).await;

	assert!(matches!(
		Third,
		Some(BeginOutcome::Overloaded { MaxInFlight: 1, MaxQueue: 1 })
	));

	assert_eq!(Handle.Read(|Status| Status.InFlight), 1);

	assert_eq!(Handle.Read(|Status| Status.Queued), 1);

	assert_eq!(Handle.Read(|Status| Status.Metrics.Queued), 1);

	assert_eq!(Handle.Read(|Status| Status.Metrics.RejectedOverloaded), 1);

	assert_eq!(
		Handle
			.Complete(1, FirstGeneration, WorkerOutcome::Exited { ExitCode: 0 })
			.await,
		Some(CompleteOutcome::Applied {
			Token: 1,

			Generation: FirstGeneration,

			Terminal: TerminalOutcome::Finished { ExitCode: 0 },
		})
	);

	let (SecondGeneration, SecondCancel) = match Pending.await {
		Ok(BeginOutcome::Admitted { Generation, Cancel, .. }) => {
			(Generation, Cancel)
		},

		_ => panic!("expected queued invocation to be promoted"),
	};

	assert_eq!(SecondGeneration, 2);

	assert_eq!(Handle.Read(|Status| Status.InFlight), 1);

	assert_eq!(Handle.Read(|Status| Status.Queued), 0);

	assert_eq!(Handle.Read(|Status| Status.Metrics.Promoted), 1);

	assert_eq!(
		Handle
			.Complete(
				2,
				SecondGeneration,
				WorkerOutcome::Exited { ExitCode: 1 }
			)
			.await,
		Some(CompleteOutcome::Applied {
			Token: 2,

			Generation: SecondGeneration,

			Terminal: TerminalOutcome::Finished { ExitCode: 1 },
		})
	);

	assert_eq!(Handle.Read(|Status| Status.InFlight), 0);

	assert_eq!(Handle.Read(|Status| Status.Metrics.Finished), 2);

	drop(SecondCancel);
}

/// Cancelling by wire operation id signals the running worker, returns its
/// PID and makes cancellation win over the worker's own exit report.
#[tokio::test]
async fn Cancel_Running_Signals_Worker_Returns_PID_And_Wins() {
	let Handle = Handle::With_Limits(Limits::default());

	let (Generation, Cancel) = Admit(&Handle, 1, "git:cancel:run").await;

	assert_eq!(
		Handle.Started(1, Generation, 777).await,
		Some(StartedOutcome::Recorded)
	);

	let Outcome =
		Handle.Cancel("git:cancel:run").await.expect("actor available");

	assert_eq!(Outcome.Matched, 1);

	assert_eq!(Outcome.PIDs, vec![777]);

	assert_eq!(Outcome.QueuedCancelled, 0);

	assert_eq!(Outcome.AlreadyCancelling, 0);

	assert!(Cancel.await.is_ok());

	assert_eq!(
		Handle.Read(|Status| Status.Entries[0].State),
		EntryState::Cancelling
	);

	assert_eq!(Handle.Read(|Status| Status.Metrics.CancelRequests), 1);

	// A second cancel finds the entry already cancelling and reports its PID
	// again without issuing a second signal.
	let Again = Handle.Cancel("git:cancel:run").await.expect("actor available");

	assert_eq!(Again.Matched, 1);

	assert_eq!(Again.AlreadyCancelling, 1);

	assert_eq!(Again.PIDs, vec![777]);

	// Even if the killed child reports a non-zero exit, cancellation wins.
	assert_eq!(
		Handle
			.Complete(1, Generation, WorkerOutcome::Exited { ExitCode: 1 })
			.await,
		Some(CompleteOutcome::Applied {
			Token: 1,

			Generation,

			Terminal: TerminalOutcome::Cancelled,
		})
	);

	let Status = Handle.Snapshot_Status();

	assert_eq!(Status.InFlight, 0);

	assert_eq!(Status.Metrics.Cancelled, 1);

	assert_eq!(Status.Metrics.Finished, 0);

	assert_eq!(Status.Metrics.CancelRequests, 2);
}

/// A queued invocation cancelled before admission is removed and answered
/// `Cancelled { Queued: true }`; the running slot is untouched.
#[tokio::test]
async fn Cancel_Queued_Replies_Cancelled_And_Frees_Queue() {
	let Handle = Handle::With_Limits(Tiny());

	let (Generation, _Cancel) = Admit(&Handle, 1, "git:busy").await;

	let Pending = Handle
		.Begin_With_Reply(2, "git:queued", None)
		.await
		.expect("actor available");

	let Outcome = Handle.Cancel("git:queued").await.expect("actor available");

	assert_eq!(Outcome.Matched, 1);

	assert_eq!(Outcome.QueuedCancelled, 1);

	assert!(Outcome.PIDs.is_empty());

	match Pending.await {
		Ok(BeginOutcome::Cancelled { Queued }) => assert!(Queued),

		_ => panic!("expected queued cancellation"),
	}

	assert_eq!(Handle.Read(|Status| Status.Queued), 0);

	assert_eq!(Handle.Read(|Status| Status.InFlight), 1);

	assert_eq!(Handle.Read(|Status| Status.Metrics.QueuedCancelled), 1);

	assert_eq!(Handle.Read(|Status| Status.Metrics.Cancelled), 1);

	// The running invocation still settles normally.
	assert_eq!(
		Handle
			.Complete(1, Generation, WorkerOutcome::Exited { ExitCode: 0 })
			.await,
		Some(CompleteOutcome::Applied {
			Token: 1,

			Generation,

			Terminal: TerminalOutcome::Finished { ExitCode: 0 },
		})
	);
}

/// Duplicate and unknown completions are rejected and counted without
/// touching the settled state.
#[tokio::test]
async fn Stale_Completions_Are_Rejected_And_Counted() {
	let Handle = Handle::With_Limits(Limits::default());

	let (Generation, _Cancel) = Admit(&Handle, 1, "git:stale").await;

	assert_eq!(
		Handle
			.Complete(1, Generation, WorkerOutcome::Exited { ExitCode: 0 })
			.await,
		Some(CompleteOutcome::Applied {
			Token: 1,

			Generation,

			Terminal: TerminalOutcome::Finished { ExitCode: 0 },
		})
	);

	// Duplicate completion for the already-settled token.
	assert_eq!(
		Handle
			.Complete(1, Generation, WorkerOutcome::Exited { ExitCode: 0 })
			.await,
		Some(CompleteOutcome::Stale { Token: 1, Generation })
	);

	// Unknown token.
	assert_eq!(
		Handle.Complete(99, Generation, WorkerOutcome::Cancelled).await,
		Some(CompleteOutcome::Stale { Token: 99, Generation })
	);

	// Wrong generation for a tracked token leaves it running.
	let (SecondGeneration, _SecondCancel) =
		Admit(&Handle, 2, "git:stale:second").await;

	assert_eq!(
		Handle
			.Complete(
				2,
				SecondGeneration.saturating_add(50),
				WorkerOutcome::Exited { ExitCode: 0 }
			)
			.await,
		Some(CompleteOutcome::Stale {
			Token: 2,

			Generation: SecondGeneration.saturating_add(50),
		})
	);

	assert_eq!(Handle.Read(|Status| Status.InFlight), 1);

	assert_eq!(
		Handle.Complete(2, SecondGeneration, WorkerOutcome::TimedOut).await,
		Some(CompleteOutcome::Applied {
			Token: 2,

			Generation: SecondGeneration,

			Terminal: TerminalOutcome::TimedOut,
		})
	);

	let Status = Handle.Snapshot_Status();

	assert_eq!(Status.Metrics.Finished, 1);

	assert_eq!(Status.Metrics.TimedOut, 1);

	assert_eq!(Status.Metrics.Completed, 2);

	assert_eq!(Status.Metrics.StaleCompletions, 3);

	assert_eq!(Status.InFlight, 0);
}

/// Shutdown closes queued invocations, signals running ones and refuses new
/// admissions; already-tracked completions still settle.
#[tokio::test]
async fn Shutdown_Cancels_Running_Closes_Queued_And_Refuses_New() {
	let Handle = Handle::With_Limits(Tiny());

	let (Generation, Cancel) = Admit(&Handle, 1, "git:shutdown:running").await;

	assert_eq!(
		Handle.Started(1, Generation, 10).await,
		Some(StartedOutcome::Recorded)
	);

	let Pending = Handle
		.Begin_With_Reply(2, "git:shutdown:queued", None)
		.await
		.expect("actor available");

	assert_eq!(
		Handle.Shutdown().await,
		Some(ShutdownOutcome::Closed { Cancelled: 1, Queued: 1 })
	);

	assert_eq!(Handle.Shutdown().await, Some(ShutdownOutcome::AlreadyClosed));

	assert!(Cancel.await.is_ok());

	match Pending.await {
		Ok(BeginOutcome::Closed) => {},

		_ => panic!("expected queued invocation to be closed"),
	}

	assert!(matches!(
		Handle.Begin(3, "git:after:shutdown", None).await,
		Some(BeginOutcome::Closed)
	));

	assert_eq!(Handle.Read(|Status| Status.Metrics.RefusedClosed), 1);

	assert_eq!(Handle.Read(|Status| Status.Closed), true);

	assert_eq!(Handle.Read(|Status| Status.Queued), 0);

	// The tracked running entry still settles its completion after shutdown.
	assert_eq!(
		Handle.Complete(1, Generation, WorkerOutcome::Cancelled).await,
		Some(CompleteOutcome::Applied {
			Token: 1,

			Generation,

			Terminal: TerminalOutcome::Cancelled,
		})
	);

	let Status = Handle.Snapshot_Status();

	assert_eq!(Status.InFlight, 0);

	assert_eq!(Status.Metrics.Cancelled, 2);

	assert_eq!(Status.Metrics.Shutdowns, 1);
}

/// Concurrent callers reusing a static wire operation id are tracked as
/// distinct generations and cancelled together.
#[tokio::test]
async fn Duplicate_Operation_IDs_Track_Distinct_Generations() {
	let Handle = Handle::With_Limits(Limits {
		MaxInFlight: 2,

		MaxQueue: 2,

		..Limits::default()
	});

	let (FirstGeneration, FirstCancel) =
		Admit(&Handle, 1, "scm:status:branch").await;

	let (SecondGeneration, SecondCancel) =
		Admit(&Handle, 2, "scm:status:branch").await;

	assert_ne!(FirstGeneration, SecondGeneration);

	assert_eq!(
		Handle.Started(1, FirstGeneration, 11).await,
		Some(StartedOutcome::Recorded)
	);

	assert_eq!(
		Handle.Started(2, SecondGeneration, 22).await,
		Some(StartedOutcome::Recorded)
	);

	let Outcome =
		Handle.Cancel("scm:status:branch").await.expect("actor available");

	assert_eq!(Outcome.Matched, 2);

	assert_eq!(Outcome.PIDs, vec![11, 22]);

	assert!(FirstCancel.await.is_ok());

	assert!(SecondCancel.await.is_ok());

	assert_eq!(
		Handle.Complete(1, FirstGeneration, WorkerOutcome::Cancelled).await,
		Some(CompleteOutcome::Applied {
			Token: 1,

			Generation: FirstGeneration,

			Terminal: TerminalOutcome::Cancelled,
		})
	);

	assert_eq!(
		Handle.Complete(2, SecondGeneration, WorkerOutcome::Cancelled).await,
		Some(CompleteOutcome::Applied {
			Token: 2,

			Generation: SecondGeneration,

			Terminal: TerminalOutcome::Cancelled,
		})
	);

	assert_eq!(Handle.Read(|Status| Status.InFlight), 0);

	assert_eq!(Handle.Read(|Status| Status.Metrics.Cancelled), 2);
}

/// Cancelling one token (deadline expiry) leaves another invocation sharing
/// the same wire operation id running.
#[tokio::test]
async fn Cancel_Token_Targets_Only_That_Invocation() {
	let Handle = Handle::With_Limits(Limits {
		MaxInFlight: 2,

		MaxQueue: 2,

		..Limits::default()
	});

	let (FirstGeneration, FirstCancel) = Admit(&Handle, 1, "git:same").await;

	let (SecondGeneration, SecondCancel) = Admit(&Handle, 2, "git:same").await;

	assert_eq!(
		Handle.Started(1, FirstGeneration, 11).await,
		Some(StartedOutcome::Recorded)
	);

	assert_eq!(
		Handle.Started(2, SecondGeneration, 22).await,
		Some(StartedOutcome::Recorded)
	);

	assert_eq!(
		Handle.Cancel_Token(1).await,
		Some(CancelTokenOutcome::Cancelled { Queued: false, PID: Some(11) })
	);

	assert_eq!(
		Handle.Cancel_Token(1).await,
		Some(CancelTokenOutcome::AlreadyCancelling { PID: Some(11) })
	);

	assert_eq!(
		Handle.Cancel_Token(404).await,
		Some(CancelTokenOutcome::Unknown)
	);

	assert!(FirstCancel.await.is_ok());

	assert_eq!(
		Handle.Read(|Status| {
			Status
				.Entries
				.iter()
				.find(|Entry| Entry.Token == 1)
				.map(|Entry| Entry.State)
		}),
		Some(EntryState::Cancelling)
	);

	assert_eq!(
		Handle.Read(|Status| {
			Status
				.Entries
				.iter()
				.find(|Entry| Entry.Token == 2)
				.map(|Entry| Entry.State)
		}),
		Some(EntryState::Running)
	);

	assert_eq!(
		Handle.Complete(1, FirstGeneration, WorkerOutcome::Cancelled).await,
		Some(CompleteOutcome::Applied {
			Token: 1,

			Generation: FirstGeneration,

			Terminal: TerminalOutcome::Cancelled,
		})
	);

	assert_eq!(
		Handle
			.Complete(
				2,
				SecondGeneration,
				WorkerOutcome::Exited { ExitCode: 0 }
			)
			.await,
		Some(CompleteOutcome::Applied {
			Token: 2,

			Generation: SecondGeneration,

			Terminal: TerminalOutcome::Finished { ExitCode: 0 },
		})
	);

	assert_eq!(Handle.Read(|Status| Status.Metrics.Cancelled), 1);

	assert_eq!(Handle.Read(|Status| Status.Metrics.Finished), 1);

	drop(SecondCancel);
}

/// Snapshot returns tracked entries in arrival order and the ledger stays
/// bounded and sequenced.
#[tokio::test]
async fn Snapshot_Orders_By_Arrival_And_Ledger_Is_Bounded() {
	let Handle = Handle::With_Limits(Limits {
		MaxInFlight: 4,

		MaxQueue: 4,

		MaxLedger: 3,

		CommandCapacity: 16,

		..Limits::default()
	});

	for Token in 1..=6u64 {
		let _ = Admit(&Handle, Token, "git:ledger").await;
	}

	assert_eq!(Handle.Read(|Status| Status.Ledger.len()), 3);

	assert_eq!(Handle.Read(|Status| Status.LastSequence), 6);

	let Taken = Handle.Snapshot().await.expect("actor available");

	assert_eq!(Taken.InFlight, 6);

	assert_eq!(Taken.Queued, 0);

	assert_eq!(Taken.Entries.len(), 6);

	let Tokens: Vec<u64> =
		Taken.Entries.iter().map(|Entry| Entry.Token).collect();

	assert_eq!(Tokens, vec![1, 2, 3, 4, 5, 6]);

	assert_eq!(Taken.Entries[0].Generation, 1);

	assert_eq!(Taken.Entries[5].Generation, 6);

	assert_eq!(Taken.Entries[0].OperationID, "git:ledger");

	assert_eq!(Taken.Entries[0].Repo.as_deref(), Some("/repo"));

	// The snapshot itself is recorded as the newest ledger entry.
	assert_eq!(Handle.Read(|Status| Status.Ledger.len()), 3);

	assert_eq!(Handle.Read(|Status| Status.LastSequence), 7);

	assert_eq!(Handle.Read(|Status| Status.Metrics.Snapshots), 1);

	let _ = Handle.Shutdown().await;

	let After = Handle.Snapshot().await.expect("actor available");

	assert_eq!(After.Epoch, 1);

	// None of these test invocations had a worker holding its cancellation
	// receiver, so shutdown abandoned every one of them and released its slot.
	assert!(After.Entries.is_empty());

	assert_eq!(After.InFlight, 0);

	assert_eq!(Handle.Read(|Status| Status.Metrics.Cancelled), 6);

	assert_eq!(Handle.Read(|Status| Status.Metrics.Abandoned), 6);

	assert_eq!(Handle.Read(|Status| Status.Metrics.Shutdowns), 1);
}

use super::{
	Handle::Handle,
	Limits::Limits,
	Outcome::{
		BeginOutcome,
		CancelTokenOutcome,
		CompleteOutcome,
		ShutdownOutcome,
		StartedOutcome,
		TerminalOutcome,
		WorkerOutcome,
	},
	Status::EntryState,
};
