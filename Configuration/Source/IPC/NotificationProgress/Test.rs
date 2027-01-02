//! # LibraryMountain::IPC::NotificationProgress::Test: behavioural tests for `NotificationProgressActor`
//!
//! ## Contract
//!
//! - Deterministic actor tests drive `Reactor::Actor::Reactor::handle`
//!   synchronously with explicit monotonic `Now` ticks and inspect typed
//!   replies, outbox events and `Latest<Arc<Status>>` snapshots.
//! - One tokio test exercises the lazily started `Handle` facade with an
//!   injected emitter, including the real coalescing timer.
//!
//! ## Limits
//!
//! - The facade test waits for the short configured window with a bounded
//!   timeout instead of sleeping a fixed duration; it touches no Tauri handle.

fn Small_Config() -> Configuration {
	Configuration {
		Window: Duration::from_millis(16),

		TtlMs: 1000,

		MaxActive: 4,

		MaxHistory: 8,

		CommandCapacity: 16,
	}
}

fn New_Actor(
	Settings: Configuration,
) -> (NotificationProgressActor, Latest<Arc<Status>>) {
	let LatestStatus = Latest::new(Arc::new(Status::default()));

	let Actor = NotificationProgressActor::new(Settings, LatestStatus.clone());

	(Actor, LatestStatus)
}

async fn Wait_For(
	Collected: &Arc<Mutex<Vec<(String, Value)>>>,

	Predicate: impl Fn(&[(String, Value)]) -> bool,
) {
	tokio::time::timeout(Duration::from_secs(2), async {
		loop {
			if {
				let Events = Collected.lock().expect("emitter lock");

				Predicate(&Events)
			} {
				break;
			}

			tokio::task::yield_now().await;
		}
	})
	.await
	.expect("emitter observed expected events before timeout");
}

async fn Begin(
	Actor: &mut NotificationProgressActor,

	ID: &str,

	Title: &str,

	Cancellable: bool,

	Now: u64,
) -> (BeginOutcome, Vec<Event>) {
	let (Reply, Applied) = oneshot::channel();

	let mut Out = Outbox::<Event>::new();

	Actor.handle(
		Command::Begin {
			ID: ID.to_string(),
			Title: Title.to_string(),
			Cancellable,
			Now,
			Reply,
		},
		&mut Out,
	);

	(Applied.await.expect("begin reply"), Out.into_iter().collect())
}

async fn Update(
	Actor: &mut NotificationProgressActor,

	ID: &str,

	Message: &str,

	Increment: f64,

	Now: u64,
) -> (UpdateOutcome, Vec<Event>) {
	let (Reply, Applied) = oneshot::channel();

	let mut Out = Outbox::<Event>::new();

	Actor.handle(
		Command::Update {
			ID: ID.to_string(),
			Message: Message.to_string(),
			Increment,
			Now,
			Reply,
		},
		&mut Out,
	);

	(Applied.await.expect("update reply"), Out.into_iter().collect())
}

async fn End(
	Actor: &mut NotificationProgressActor,

	ID: &str,

	Now: u64,
) -> (EndOutcome, Vec<Event>) {
	let (Reply, Applied) = oneshot::channel();

	let mut Out = Outbox::<Event>::new();

	Actor.handle(Command::End { ID: ID.to_string(), Now, Reply }, &mut Out);

	(Applied.await.expect("end reply"), Out.into_iter().collect())
}

async fn Cancel(
	Actor: &mut NotificationProgressActor,

	ID: &str,

	Now: u64,
) -> (CancelOutcome, Vec<Event>) {
	let (Reply, Applied) = oneshot::channel();

	let mut Out = Outbox::<Event>::new();

	Actor.handle(Command::Cancel { ID: ID.to_string(), Now, Reply }, &mut Out);

	(Applied.await.expect("cancel reply"), Out.into_iter().collect())
}

fn Flush_Due(
	Actor: &mut NotificationProgressActor,

	ID: &str,

	Generation: u64,

	Now: u64,
) -> Vec<Event> {
	let mut Out = Outbox::<Event>::new();

	Actor.handle(
		Command::FlushDue { ID: ID.to_string(), Generation, Now },
		&mut Out,
	);

	Out.into_iter().collect()
}

async fn Shutdown(Actor: &mut NotificationProgressActor) -> ShutdownOutcome {
	let (Reply, Applied) = oneshot::channel();

	let mut Out = Outbox::<Event>::new();

	Actor.handle(Command::Shutdown { Reply }, &mut Out);

	Applied.await.expect("shutdown reply")
}

#[tokio::test]
async fn BeginEmitsExactLegacyPayload() {
	let (mut Actor, LatestStatus) = New_Actor(Small_Config());

	let (Outcome, Events) =
		Begin(&mut Actor, "progress-1", "Indexing", true, 1000).await;

	assert_eq!(
		Outcome,
		BeginOutcome::Started { Generation: 1, Evicted: false }
	);

	assert_eq!(Events.len(), 1);

	match &Events[0] {
		Event::Emit { Channel, Payload, Kind } => {
			assert_eq!(*Channel, "sky://notification/progress-begin");

			assert_eq!(*Kind, EmitKind::Begin);

			assert_eq!(
				*Payload,
				json!({
					"cancellable": true,
					"id": "progress-1",
					"title": "Indexing",
				})
			);
		},

		Other => panic!("unexpected event: {Other:?}"),
	}

	let Status = LatestStatus.borrow().clone();

	assert_eq!(Status.Active.len(), 1);

	assert_eq!(Status.Active[0].ID, "progress-1");

	assert!(!Status.Active[0].Pending);

	assert!(!Status.Active[0].TimerArmed);

	assert_eq!(Status.Metrics.Begins, 1);
}

#[tokio::test]
async fn UpdatesCoalesceWithinWindowAndFlushOnTimer() {
	let (mut Actor, LatestStatus) = New_Actor(Small_Config());

	Begin(&mut Actor, "progress-2", "Indexing", false, 1000).await;

	let (First, Events) =
		Update(&mut Actor, "progress-2", "Indexing", 0.25, 1010).await;

	assert_eq!(First, UpdateOutcome::Queued { Generation: 1 });

	assert_eq!(Events.len(), 1);

	assert!(matches!(
		&Events[0],

		Event::ArmFlush { ID, Generation:1, After }
			if ID == "progress-2" && *After == Duration::from_millis(16)
	));

	let (Second, Events) =
		Update(&mut Actor, "progress-2", "Scanning", 0.5, 1012).await;

	assert_eq!(Second, UpdateOutcome::Merged { Generation: 1 });

	assert!(Events.is_empty());

	let Events = Flush_Due(&mut Actor, "progress-2", 1, 1026);

	assert_eq!(Events.len(), 1);

	match &Events[0] {
		Event::Emit { Channel, Payload, Kind } => {
			assert_eq!(*Channel, "sky://notification/progress-update");

			assert_eq!(*Kind, EmitKind::Update);

			assert_eq!(
				*Payload,
				json!({
					"id": "progress-2",
					"increment": 0.75,
					"message": "Scanning",
				})
			);
		},

		Other => panic!("unexpected event: {Other:?}"),
	}

	let Status = LatestStatus.borrow().clone();

	assert_eq!(Status.Active[0].TotalIncrement, 0.75);

	assert!(!Status.Active[0].Pending);

	assert!(!Status.Active[0].TimerArmed);

	assert_eq!(Status.Metrics.Queued, 1);

	assert_eq!(Status.Metrics.Merged, 1);

	assert_eq!(Status.Metrics.UpdatesEmitted, 1);

	assert_eq!(Status.Metrics.Flushes, 1);

	// Repeating the last emitted message with no increment is suppressed.
	let (Deduped, Events) =
		Update(&mut Actor, "progress-2", "Scanning", 0.0, 1030).await;

	assert_eq!(Deduped, UpdateOutcome::Deduped { Generation: 1 });

	assert!(Events.is_empty());

	assert_eq!(LatestStatus.borrow().Metrics.Deduped, 1);

	// A new message arms a fresh timer.
	let (Queued, Events) =
		Update(&mut Actor, "progress-2", "Done", 0.0, 1031).await;

	assert_eq!(Queued, UpdateOutcome::Queued { Generation: 1 });

	assert!(matches!(&Events[0], Event::ArmFlush { .. }));
}

#[tokio::test]
async fn EndFlushesPendingUpdateBeforeEnd() {
	let (mut Actor, LatestStatus) = New_Actor(Small_Config());

	Begin(&mut Actor, "progress-3", "Indexing", false, 1000).await;

	let (Queued, _) =
		Update(&mut Actor, "progress-3", "Almost", 0.5, 1010).await;

	assert_eq!(Queued, UpdateOutcome::Queued { Generation: 1 });

	let (Ended, Events) = End(&mut Actor, "progress-3", 1020).await;

	assert_eq!(Ended, EndOutcome::Ended { Generation: 1, Flushed: true });

	assert_eq!(Events.len(), 2);

	match &Events[0] {
		Event::Emit { Channel, Payload, Kind } => {
			assert_eq!(*Channel, "sky://notification/progress-update");

			assert_eq!(*Kind, EmitKind::Update);

			assert_eq!(
				*Payload,
				json!({
					"id": "progress-3",
					"increment": 0.5,
					"message": "Almost",
				})
			);
		},

		Other => panic!("unexpected event: {Other:?}"),
	}

	match &Events[1] {
		Event::Emit { Channel, Payload, Kind } => {
			assert_eq!(*Channel, "sky://notification/progress-end");

			assert_eq!(*Kind, EmitKind::End);

			assert_eq!(*Payload, json!({ "id": "progress-3" }));
		},

		Other => panic!("unexpected event: {Other:?}"),
	}

	let Status = LatestStatus.borrow().clone();

	assert!(Status.Active.is_empty());

	assert_eq!(Status.History.len(), 1);

	assert_eq!(Status.History[0].Kind, HistoryKind::Ended);

	assert_eq!(Status.Metrics.Ends, 1);

	// A timer that fires after the item ended is stale and emits nothing.
	let Events = Flush_Due(&mut Actor, "progress-3", 1, 1026);

	assert!(Events.is_empty());

	assert_eq!(LatestStatus.borrow().Metrics.StaleFlushes, 1);
}

#[tokio::test]
async fn UnknownIDsReturnPassthroughWithoutEvents() {
	let (mut Actor, LatestStatus) = New_Actor(Small_Config());

	let (Updated, Events) = Update(&mut Actor, "missing", "x", 1.0, 1000).await;

	assert_eq!(Updated, UpdateOutcome::Passthrough);

	assert!(Events.is_empty());

	let (Ended, Events) = End(&mut Actor, "missing", 1000).await;

	assert_eq!(Ended, EndOutcome::Passthrough);

	assert!(Events.is_empty());

	let (Cancelled, Events) = Cancel(&mut Actor, "missing", 1000).await;

	assert_eq!(Cancelled, CancelOutcome::Passthrough);

	assert!(Events.is_empty());

	let Status = LatestStatus.borrow().clone();

	assert_eq!(Status.Metrics.Passthrough, 3);

	assert_eq!(Status.Metrics.UnknownEnds, 1);

	assert!(Status.Active.is_empty());
}

#[tokio::test]
async fn ExpiredItemsFlushPendingAndEmitEnd() {
	let (mut Actor, LatestStatus) =
		New_Actor(Configuration { TtlMs: 1000, ..Small_Config() });

	Begin(&mut Actor, "progress-4", "Indexing", false, 0).await;

	Update(&mut Actor, "progress-4", "Working", 0.4, 100).await;

	let (Started, Events) =
		Begin(&mut Actor, "progress-5", "Next", false, 2000).await;

	assert_eq!(
		Started,
		BeginOutcome::Started { Generation: 2, Evicted: false }
	);

	// Expiry of progress-4 emits its pending update, then an Expired end,
	// before the new begin event.
	assert_eq!(Events.len(), 3);

	assert!(matches!(
		&Events[0],

		Event::Emit { Payload, Kind:EmitKind::Update, .. }
			if Payload["id"] == json!("progress-4")
				&& Payload["increment"] == json!(0.4)
	));

	assert!(matches!(
		&Events[1],

		Event::Emit { Payload, Kind:EmitKind::Expired, .. }
			if Payload["id"] == json!("progress-4")
	));

	assert!(matches!(
		&Events[2],

		Event::Emit { Payload, Kind:EmitKind::Begin, .. }
			if Payload["id"] == json!("progress-5")
	));

	let Status = LatestStatus.borrow().clone();

	assert_eq!(Status.Active.len(), 1);

	assert_eq!(Status.Active[0].ID, "progress-5");

	assert_eq!(Status.Metrics.Expired, 1);

	assert_eq!(Status.History[0].ID, "progress-4");

	assert_eq!(Status.History[0].Kind, HistoryKind::Expired);

	// The stale timer for the expired generation emits nothing.
	let Events = Flush_Due(&mut Actor, "progress-4", 1, 2001);

	assert!(Events.is_empty());

	assert_eq!(LatestStatus.borrow().Metrics.StaleFlushes, 1);
}

#[tokio::test]
async fn MaxActiveEvictsOldestWithEndEvent() {
	let (mut Actor, LatestStatus) =
		New_Actor(Configuration { MaxActive: 2, ..Small_Config() });

	Begin(&mut Actor, "a", "A", false, 1).await;

	Begin(&mut Actor, "b", "B", false, 2).await;

	let (Started, Events) = Begin(&mut Actor, "c", "C", false, 3).await;

	assert_eq!(Started, BeginOutcome::Started { Generation: 3, Evicted: true });

	assert_eq!(Events.len(), 2);

	assert!(matches!(
		&Events[0],

		Event::Emit { Payload, Kind:EmitKind::Evicted, .. }
			if Payload["id"] == json!("a")
	));

	assert!(matches!(&Events[1], Event::Emit { Kind: EmitKind::Begin, .. }));

	let Status = LatestStatus.borrow().clone();

	assert_eq!(Status.Active.len(), 2);

	assert_eq!(Status.Active[0].ID, "b");

	assert_eq!(Status.Active[1].ID, "c");

	assert_eq!(Status.History[0].ID, "a");

	assert_eq!(Status.History[0].Kind, HistoryKind::Evicted);

	assert_eq!(Status.Metrics.Evicted, 1);
}

#[tokio::test]
async fn CancelFlushesPendingAndRecordsHistory() {
	let (mut Actor, LatestStatus) = New_Actor(Small_Config());

	Begin(&mut Actor, "progress-6", "Indexing", true, 1000).await;

	Update(&mut Actor, "progress-6", "Stopping", 0.1, 1010).await;

	let (Cancelled, Events) = Cancel(&mut Actor, "progress-6", 1011).await;

	assert_eq!(Cancelled, CancelOutcome::Cancelled { Generation: 1 });

	assert_eq!(Events.len(), 2);

	assert!(matches!(&Events[0], Event::Emit { Kind: EmitKind::Update, .. }));

	assert!(matches!(
		&Events[1],

		Event::Emit { Payload, Kind:EmitKind::Cancelled, .. }
			if Payload["id"] == json!("progress-6")
	));

	let Status = LatestStatus.borrow().clone();

	assert!(Status.Active.is_empty());

	assert_eq!(Status.History[0].Kind, HistoryKind::Cancelled);

	assert_eq!(Status.Metrics.Cancelled, 1);
}

#[tokio::test]
async fn ShutdownClearsStateAndRefusesFurtherWrites() {
	let (mut Actor, LatestStatus) = New_Actor(Small_Config());

	Begin(&mut Actor, "progress-7", "Indexing", false, 1000).await;

	Update(&mut Actor, "progress-7", "Working", 0.2, 1001).await;

	let (Reply, Applied) = oneshot::channel();

	let mut Out = Outbox::<Event>::new();

	Actor.handle(Command::Shutdown { Reply }, &mut Out);

	let Events: Vec<Event> = Out.into_iter().collect();

	assert_eq!(
		Applied.await.expect("shutdown reply"),
		ShutdownOutcome::Closed { Active: 1, Pending: 1 }
	);

	assert!(Events.iter().any(|Event| {
		matches!(Event, Event::Shutdown { Active: 1, Pending: 1 })
	}));

	assert_eq!(Shutdown(&mut Actor).await, ShutdownOutcome::AlreadyClosed);

	let (BeginRefused, Events) =
		Begin(&mut Actor, "progress-8", "Late", false, 1002).await;

	assert_eq!(BeginRefused, BeginOutcome::Passthrough);

	assert!(Events.is_empty());

	let (UpdateRefused, Events) =
		Update(&mut Actor, "progress-8", "Late", 1.0, 1003).await;

	assert_eq!(UpdateRefused, UpdateOutcome::Passthrough);

	assert!(Events.is_empty());

	let (EndRefused, Events) = End(&mut Actor, "progress-8", 1004).await;

	assert_eq!(EndRefused, EndOutcome::Passthrough);

	assert!(Events.is_empty());

	let (CancelRefused, Events) = Cancel(&mut Actor, "progress-8", 1005).await;

	assert_eq!(CancelRefused, CancelOutcome::Passthrough);

	assert!(Events.is_empty());

	assert!(Flush_Due(&mut Actor, "progress-7", 1, 1006).is_empty());

	let Status = LatestStatus.borrow().clone();

	assert!(Status.Closed);

	assert!(Status.Active.is_empty());

	assert_eq!(Status.Metrics.RefusedClosed, 4);

	assert_eq!(Status.Metrics.Shutdowns, 1);

	assert_eq!(Status.Metrics.StaleFlushes, 1);
}

#[tokio::test]
async fn HistoryIsBounded() {
	let (mut Actor, LatestStatus) =
		New_Actor(Configuration { MaxHistory: 2, ..Small_Config() });

	for (Index, ID) in ["h1", "h2", "h3"].into_iter().enumerate() {
		let Now = 1000 + Index as u64;

		Begin(&mut Actor, ID, "T", false, Now).await;

		End(&mut Actor, ID, Now + 1).await;
	}

	let Status = LatestStatus.borrow().clone();

	assert_eq!(Status.History.len(), 2);

	let IDs: Vec<&str> =
		Status.History.iter().map(|Entry| Entry.ID.as_str()).collect();

	assert_eq!(IDs, vec!["h2", "h3"]);
}

#[tokio::test]
async fn RestartedIDFlushesAndEndsOldGeneration() {
	let (mut Actor, LatestStatus) = New_Actor(Small_Config());

	let (First, _) = Begin(&mut Actor, "progress-9", "One", false, 1000).await;

	assert_eq!(First, BeginOutcome::Started { Generation: 1, Evicted: false });

	Update(&mut Actor, "progress-9", "Pending", 0.3, 1001).await;

	let (Restarted, Events) =
		Begin(&mut Actor, "progress-9", "Two", false, 1002).await;

	assert_eq!(Restarted, BeginOutcome::Restarted { Generation: 2 });

	assert_eq!(Events.len(), 3);

	assert!(matches!(
		&Events[0],

		Event::Emit { Payload, Kind:EmitKind::Update, .. }
			if Payload["increment"] == json!(0.3)
	));

	assert!(matches!(&Events[1], Event::Emit { Kind: EmitKind::End, .. }));

	assert!(matches!(
		&Events[2],

		Event::Emit { Payload, Kind:EmitKind::Begin, .. }
			if Payload["title"] == json!("Two")
	));

	let Status = LatestStatus.borrow().clone();

	assert_eq!(Status.Active.len(), 1);

	assert_eq!(Status.Active[0].Generation, 2);

	assert_eq!(Status.History[0].Generation, 1);

	assert_eq!(Status.History[0].Kind, HistoryKind::Restarted);

	assert_eq!(Status.Metrics.Restarts, 1);

	// The old generation's timer is stale and emits nothing.
	let Events = Flush_Due(&mut Actor, "progress-9", 1, 1018);

	assert!(Events.is_empty());

	assert_eq!(LatestStatus.borrow().Metrics.StaleFlushes, 1);
}

#[tokio::test]
async fn HandleFacadeCoalescesAndFlushesThroughTimer() {
	let Collected: Arc<Mutex<Vec<(String, Value)>>> =
		Arc::new(Mutex::new(Vec::new()));

	let Sink = Arc::clone(&Collected);

	let Emitter: Emitter = Arc::new(move |Channel: &str, Payload: Value| {
		Sink.lock().expect("emitter lock").push((Channel.to_string(), Payload));
	});

	let State = Handle::With_Emitter(
		Configuration {
			Window: Duration::from_millis(10),

			TtlMs: 60_000,

			MaxActive: 8,

			MaxHistory: 8,

			CommandCapacity: 16,
		},
		Emitter,
	);

	assert!(matches!(
		State
			.Begin("progress-10".to_string(), "Indexing".to_string(), false)
			.await,
		Some(BeginOutcome::Started { .. })
	));

	assert!(matches!(
		State.Update("progress-10".to_string(), "One".to_string(), 0.25).await,
		Some(UpdateOutcome::Queued { .. })
	));

	assert!(matches!(
		State.Update("progress-10".to_string(), "Two".to_string(), 0.25).await,
		Some(UpdateOutcome::Merged { .. })
	));

	Wait_For(&Collected, |Events| {
		Events.iter().any(|(Channel, Payload)| {
			Channel == "sky://notification/progress-update"
				&& Payload["id"] == json!("progress-10")
				&& Payload["increment"] == json!(0.5)
				&& Payload["message"] == json!("Two")
		})
	})
	.await;

	assert!(matches!(
		State.End("progress-10".to_string()).await,
		Some(EndOutcome::Ended { Flushed: false, .. })
	));

	Wait_For(&Collected, |Events| {
		Events.iter().any(|(Channel, Payload)| {
			Channel == "sky://notification/progress-end"
				&& Payload["id"] == json!("progress-10")
		})
	})
	.await;

	let Events = Collected.lock().expect("emitter lock").clone();

	let Begin_Index = Events
		.iter()
		.position(|(Channel, _)| Channel == "sky://notification/progress-begin")
		.expect("begin emitted");

	let Update_Index = Events
		.iter()
		.position(|(Channel, Payload)| {
			Channel == "sky://notification/progress-update"
				&& Payload["increment"] == json!(0.5)
		})
		.expect("coalesced update emitted");

	let End_Index = Events
		.iter()
		.position(|(Channel, _)| Channel == "sky://notification/progress-end")
		.expect("end emitted");

	assert!(Begin_Index < Update_Index && Update_Index < End_Index);

	let Status = State.Snapshot_Status();

	assert_eq!(Status.Metrics.UpdatesEmitted, 1);

	assert_eq!(Status.Metrics.Merged, 1);

	assert!(Status.Active.is_empty());

	assert!(matches!(
		State.Shutdown().await,
		Some(ShutdownOutcome::Closed { .. })
	));
}

use std::{
	sync::{Arc, Mutex},
	time::Duration,
};

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;
use serde_json::{Value, json};
use tokio::sync::oneshot;

use super::{
	Actor::NotificationProgressActor,
	Command::Command,
	Config::Configuration,
	Event::{EmitKind, Event},
	Handle::{Emitter, Handle},
	Outcome::{
		BeginOutcome,
		CancelOutcome,
		EndOutcome,
		ShutdownOutcome,
		UpdateOutcome,
	},
	Status::{HistoryKind, Status},
};
