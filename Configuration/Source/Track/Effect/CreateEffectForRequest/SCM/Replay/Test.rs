//! # CreateEffectForRequest::SCM::Replay::Test: behavioural tests for `SCMReplayActor`
//!
//! ## Contract
//!
//! - Drives the actor synchronously through `Reactor::Actor::Reactor::handle`
//!   with explicit commands and inspects the typed replies, outbox events and
//!   `Latest<Arc<Status>>` snapshots.
//! - One tokio test exercises the lazily started `Handle` facade end to end.
//!
//! ## Limits
//!
//! - Tests use small `Limits` so eviction and ledger bounds are exercised
//!   without large payloads; the default per-provider ceiling is pinned by the
//!   parent `Replay` tests.
//! - No wall-clock sleeps are used.

use std::sync::Arc;

use ::Reactor::{
	Actor::{Outbox, Reactor},
	Latest,
};
use serde_json::{Value, json};
use tokio::sync::oneshot;

use super::{
	Actor::SCMReplayActor,
	Command::Command,
	Event::Event,
	Handle::Handle,
	Limits::Limits,
	Outcome::{ForgetOutcome, RecordOutcome, ShutdownOutcome},
	Snapshot::Snapshot,
	Status::{LedgerKind, Status},
};

fn Small_Limits() -> Limits {
	Limits { MaxRetained:4, MaxProviders:4, MaxLedger:8, CommandCapacity:16 }
}

fn New_Actor(Bounds:Limits) -> (SCMReplayActor, Latest<Arc<Status>>) {
	let LatestStatus = Latest::new(Arc::new(Status::default()));

	let Actor = SCMReplayActor::new(Bounds, LatestStatus.clone());

	(Actor, LatestStatus)
}

async fn Record(
	Actor:&mut SCMReplayActor,

	Handle:u32,

	Payload:Value,
) -> (RecordOutcome, Vec<Event>) {
	let (Reply, Applied) = oneshot::channel();

	let mut Out = Outbox::<Event>::new();

	Actor.handle(
		Command::Record { Handle, Payload, ExpectedGeneration:None, Reply },
		&mut Out,
	);

	(Applied.await.expect("record reply"), Out.into_iter().collect())
}

async fn Record_Expected(
	Actor:&mut SCMReplayActor,

	Handle:u32,

	Expected:u64,

	Payload:Value,
) -> (RecordOutcome, Vec<Event>) {
	let (Reply, Applied) = oneshot::channel();

	let mut Out = Outbox::<Event>::new();

	Actor.handle(
		Command::Record {
			Handle,
			Payload,
			ExpectedGeneration:Some(Expected),
			Reply,
		},
		&mut Out,
	);

	(Applied.await.expect("record reply"), Out.into_iter().collect())
}

async fn Forget(
	Actor:&mut SCMReplayActor,

	Handle:u32,

	Expected:Option<u64>,
) -> (ForgetOutcome, Vec<Event>) {
	let (Reply, Applied) = oneshot::channel();

	let mut Out = Outbox::<Event>::new();

	Actor.handle(
		Command::Forget { Handle, ExpectedGeneration:Expected, Reply },
		&mut Out,
	);

	(Applied.await.expect("forget reply"), Out.into_iter().collect())
}

async fn Take_Snapshot(Actor:&mut SCMReplayActor) -> Snapshot {
	let (Reply, Taken) = oneshot::channel();

	let mut Out = Outbox::<Event>::new();

	Actor.handle(Command::Snapshot { Reply }, &mut Out);

	Taken.await.expect("snapshot reply")
}

async fn Shutdown(Actor:&mut SCMReplayActor) -> ShutdownOutcome {
	let (Reply, Applied) = oneshot::channel();

	let mut Out = Outbox::<Event>::new();

	Actor.handle(Command::Shutdown { Reply }, &mut Out);

	Applied.await.expect("shutdown reply")
}

fn Label(Handle:u32, Label:&str) -> Value {
	json!({ "op":"updateGroupLabel", "scmHandle":Handle, "groupHandle":1, "label":Label })
}

fn Splice(Handle:u32, Splices:Value) -> Value {
	json!({ "op":"spliceResourceStates", "scmHandle":Handle, "splices":Splices })
}

#[tokio::test]
async fn RecordCompactsConsecutiveSplicesAndKeepsInterveningOrder() {
	let (mut Actor, _Status) = New_Actor(Small_Limits());

	let (First, _) = Record(&mut Actor, 1, Splice(1, json!([[0, 1]]))).await;

	assert!(matches!(First, RecordOutcome::Appended { .. }));

	let (Second, Events) =
		Record(&mut Actor, 1, Splice(1, json!([[1, 0]]))).await;

	assert!(matches!(Second, RecordOutcome::Compacted { .. }));

	assert!(
		Events
			.iter()
			.any(|Event| matches!(Event, Event::Compacted { Handle:1, .. }))
	);

	Record(&mut Actor, 1, Label(1, "Changes")).await;

	let (Third, _) = Record(&mut Actor, 1, Splice(1, json!([[0, 2]]))).await;

	assert!(matches!(Third, RecordOutcome::Appended { .. }));

	let Taken = Take_Snapshot(&mut Actor).await;

	assert_eq!(Taken.Commands.len(), 3);

	assert_eq!(Taken.Commands[0]["splices"].as_array().map(Vec::len), Some(2));

	assert_eq!(Taken.Commands[1]["op"], json!("updateGroupLabel"));

	assert_eq!(Taken.Commands[2]["splices"], json!([[0, 2]]));
}

#[tokio::test]
async fn PerProviderBoundEvictsOldestEntries() {
	let Bounds = Limits { MaxRetained:2, ..Small_Limits() };

	let (mut Actor, LatestStatus) = New_Actor(Bounds);

	Record(&mut Actor, 7, Label(7, "a")).await;

	Record(&mut Actor, 7, Label(7, "b")).await;

	let (Third, Events) = Record(&mut Actor, 7, Label(7, "c")).await;

	assert_eq!(Third, RecordOutcome::Evicted { Generation:1, Dropped:1 });

	assert!(Events.iter().any(|Event| {
		matches!(Event, Event::Evicted { Handle:7, Dropped:1, .. })
	}));

	let Taken = Take_Snapshot(&mut Actor).await;

	assert_eq!(Taken.Commands.len(), 2);

	assert_eq!(Taken.Commands[0]["label"], json!("b"));

	assert_eq!(Taken.Commands[1]["label"], json!("c"));

	let Status = LatestStatus.borrow().clone();

	let Provider = Status.Providers.get(&7).expect("provider status");

	assert_eq!(Provider.Retained, 2);

	assert_eq!(Provider.Dropped, 1);

	assert_eq!(Status.Metrics.Recorded, 3);

	assert_eq!(Status.Metrics.Evicted, 1);

	assert!(Status.Ledger.iter().any(|Entry| {
		matches!(Entry.Kind, LedgerKind::Evicted { Dropped:1 })
	}));
}

#[tokio::test]
async fn ForgetBumpsGenerationAndStaleForgetPreservesNewerLog() {
	let (mut Actor, LatestStatus) = New_Actor(Small_Limits());

	Record(&mut Actor, 11, Label(11, "old")).await;

	let FirstGeneration =
		LatestStatus.borrow().Providers.get(&11).expect("provider").Generation;

	assert!(FirstGeneration > 0);

	let (Cleared, Events) = Forget(&mut Actor, 11, Some(FirstGeneration)).await;

	assert_eq!(
		Cleared,
		ForgetOutcome::Cleared { Generation:FirstGeneration, Removed:1 }
	);

	assert!(Events.iter().any(|Event| {
		matches!(Event, Event::Forgotten { Handle:11, Removed:1, .. })
	}));

	assert!(Take_Snapshot(&mut Actor).await.Commands.is_empty());

	Record(&mut Actor, 11, Label(11, "new")).await;

	let SecondGeneration =
		LatestStatus.borrow().Providers.get(&11).expect("provider").Generation;

	assert!(SecondGeneration > FirstGeneration);

	let (Stale, Events) = Forget(&mut Actor, 11, Some(FirstGeneration)).await;

	assert_eq!(
		Stale,
		ForgetOutcome::Stale {
			Expected:FirstGeneration,
			Current:SecondGeneration,
		}
	);

	assert!(Events.iter().any(|Event| {
		matches!(Event, Event::StaleRejected { Handle:11, .. })
	}));

	let Taken = Take_Snapshot(&mut Actor).await;

	assert_eq!(Taken.Commands.len(), 1);

	assert_eq!(Taken.Commands[0]["label"], json!("new"));

	let Status = LatestStatus.borrow().clone();

	assert_eq!(Status.Metrics.StaleRejected, 1);

	assert!(
		Status
			.Ledger
			.iter()
			.any(|Entry| matches!(Entry.Kind, LedgerKind::StaleRejected))
	);
}

#[tokio::test]
async fn RecordExpectedRejectsStaleGeneration() {
	let (mut Actor, LatestStatus) = New_Actor(Small_Limits());

	Record(&mut Actor, 13, Label(13, "current")).await;

	let Generation =
		LatestStatus.borrow().Providers.get(&13).expect("provider").Generation;

	let (Stale, _) =
		Record_Expected(&mut Actor, 13, Generation + 100, Label(13, "late"))
			.await;

	assert!(matches!(Stale, RecordOutcome::Stale { .. }));

	let Taken = Take_Snapshot(&mut Actor).await;

	assert_eq!(Taken.Commands.len(), 1);

	assert_eq!(Taken.Commands[0]["label"], json!("current"));

	let (Accepted, _) =
		Record_Expected(&mut Actor, 13, Generation, Label(13, "next")).await;

	assert!(matches!(Accepted, RecordOutcome::Appended { .. }));

	assert_eq!(Take_Snapshot(&mut Actor).await.Commands.len(), 2);

	assert_eq!(LatestStatus.borrow().Metrics.StaleRejected, 1);
}

#[tokio::test]
async fn ProviderTableEvictsLeastRecentlyTouched() {
	let Bounds = Limits { MaxProviders:2, ..Small_Limits() };

	let (mut Actor, LatestStatus) = New_Actor(Bounds);

	Record(&mut Actor, 1, Label(1, "a")).await;

	Record(&mut Actor, 2, Label(2, "b")).await;

	// Touch provider 1 so provider 2 becomes the least recently used entry.
	Record(&mut Actor, 1, Label(1, "c")).await;

	let (_, Events) = Record(&mut Actor, 3, Label(3, "d")).await;

	assert!(Events.iter().any(|Event| {
		matches!(Event, Event::Evicted { Handle:2, Dropped:1, .. })
	}));

	let Status = LatestStatus.borrow().clone();

	assert!(Status.Providers.contains_key(&1));

	assert!(!Status.Providers.contains_key(&2));

	assert!(Status.Providers.contains_key(&3));

	let Taken = Take_Snapshot(&mut Actor).await;

	let Labels:Vec<&str> = Taken
		.Commands
		.iter()
		.filter_map(|Command| Command.get("label").and_then(Value::as_str))
		.collect();

	assert_eq!(Labels, vec!["a", "c", "d"]);

	assert_eq!(Status.Metrics.Evicted, 1);
}

#[tokio::test]
async fn SnapshotOrdersByHandleThenArrival() {
	let (mut Actor, _Status) = New_Actor(Small_Limits());

	Record(&mut Actor, 5, Label(5, "first")).await;

	Record(&mut Actor, 3, Label(3, "second")).await;

	Record(&mut Actor, 5, Label(5, "third")).await;

	let Taken = Take_Snapshot(&mut Actor).await;

	let Labels:Vec<&str> = Taken
		.Commands
		.iter()
		.filter_map(|Command| Command.get("label").and_then(Value::as_str))
		.collect();

	assert_eq!(Labels, vec!["second", "first", "third"]);

	assert_eq!(Taken.Epoch, 0);
}

#[tokio::test]
async fn ShutdownClearsStateAndRefusesFurtherWrites() {
	let (mut Actor, LatestStatus) = New_Actor(Small_Limits());

	Record(&mut Actor, 1, Label(1, "a")).await;

	Record(&mut Actor, 1, Label(1, "b")).await;

	assert_eq!(
		Shutdown(&mut Actor).await,
		ShutdownOutcome::Closed { Providers:1, Commands:2 }
	);

	assert!(Take_Snapshot(&mut Actor).await.Commands.is_empty());

	let (Refused, Events) = Record(&mut Actor, 1, Label(1, "late")).await;

	assert_eq!(Refused, RecordOutcome::Closed);

	assert!(Events.iter().any(|Event| matches!(Event, Event::RefusedClosed)));

	let (ForgetRefused, _) = Forget(&mut Actor, 1, None).await;

	assert_eq!(ForgetRefused, ForgetOutcome::Closed);

	assert_eq!(Shutdown(&mut Actor).await, ShutdownOutcome::AlreadyClosed);

	let Status = LatestStatus.borrow().clone();

	assert!(Status.Closed);

	// Both the refused Record and the refused Forget are counted.
	assert_eq!(Status.Metrics.RefusedClosed, 2);

	assert_eq!(Status.Metrics.Shutdowns, 1);

	assert!(Status.Providers.is_empty());

	assert_eq!(
		Status.Ledger.back().map(|Entry| Entry.Kind),
		Some(LedgerKind::RefusedClosed)
	);
}

#[tokio::test]
async fn LedgerIsBoundedAndSequenced() {
	let Bounds = Limits { MaxLedger:3, ..Small_Limits() };

	let (mut Actor, LatestStatus) = New_Actor(Bounds);

	for Index in 0..5 {
		Record(&mut Actor, 1, Label(1, &format!("{Index}"))).await;
	}

	let Status = LatestStatus.borrow().clone();

	assert_eq!(Status.Ledger.len(), 3);

	let Sequences:Vec<u64> =
		Status.Ledger.iter().map(|Entry| Entry.Sequence).collect();

	assert_eq!(Sequences, vec![3, 4, 5]);

	assert_eq!(Status.LastSequence, 5);

	assert_eq!(Status.Metrics.Recorded, 5);
}

#[tokio::test]
async fn HandleFacadeOwnsStateAndReplies() {
	let Bounds = Limits {
		MaxRetained:2,

		MaxProviders:2,

		MaxLedger:4,

		CommandCapacity:8,
	};

	let State = Handle::With_Limits(Bounds);

	for Label_ in ["a", "b", "c"] {
		let Outcome = State.Record(21, Label(21, Label_)).await;

		assert!(matches!(
			Outcome,
			Some(RecordOutcome::Appended { .. })
				| Some(RecordOutcome::Evicted { .. })
		));
	}

	let Taken = State.Snapshot().await.expect("snapshot reply");

	assert_eq!(Taken.Commands.len(), 2);

	let Generation = State.Generation(21);

	assert!(Generation > 0);

	assert_eq!(State.Snapshot_Status().Metrics.Recorded, 3);

	let Stale = State.Forget_Expected(21, Generation + 1).await;

	assert!(matches!(Stale, Some(ForgetOutcome::Stale { .. })));

	assert_eq!(
		State.Snapshot().await.expect("snapshot reply").Commands.len(),
		2
	);

	let Closed = State.Shutdown().await;

	assert!(matches!(
		Closed,
		Some(ShutdownOutcome::Closed { Providers:1, Commands:2 })
	));

	assert_eq!(
		State.Record(21, Label(21, "late")).await,
		Some(RecordOutcome::Closed)
	);

	assert!(
		State.Snapshot().await.expect("snapshot reply").Commands.is_empty()
	);
}

/// The actor's default bounds reuse the legacy per-provider ceiling, so the
/// non-Reactor retained log and the Reactor actor evict at the same count.
#[test]
fn DefaultLimitsMatchLegacyRetainedCeiling() {
	assert_eq!(Limits::default().MaxRetained, super::MaxRetained);
}
