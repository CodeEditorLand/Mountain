//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::Test::PendingRequestsInsertRemoveComplete: PendingRequestsInsertRemoveComplete

#[tokio::test]
async fn Fn() {

	let State = DebugState::default();

	// Sequence allocation starts at one and advances through the actor.
	assert_eq!(State.NextDapSequence().await, 1);

	assert_eq!(State.NextDapSequence().await, 2);

	assert_eq!(State.Pending.Read(|Snapshot| Snapshot.NextDapSeq), 3);

	// Insert: the pending id is visible and the waiter is registered.
	let Seq = 10u64;

	let Receiver = State.RegisterPendingDapRequest(Seq).await;

	assert!(
		State
			.Pending
			.Read(|Snapshot| Snapshot.PendingDapRequests.contains(&Seq))
	);

	let Message = json!({
		"request_seq": Seq,
		"type": "response",
	});

	// Complete: resolving removes the id and delivers the response.
	assert!(State.ResolvePendingDapRequest(Seq, &Message).await);

	assert_eq!(Receiver.await.expect("response delivered"), Message);

	assert!(!State.ResolvePendingDapRequest(Seq, &Message).await);

	assert!(
		!State
			.Pending
			.Read(|Snapshot| Snapshot.PendingDapRequests.contains(&Seq))
	);

	// Absent sequence reports no waiter.
	assert!(!State.ResolvePendingDapRequest(999, &Message).await);

	// Cancel: removing drops the sender, so the waiter sees a closed channel.
	let Cancelled = State.RegisterPendingDapRequest(5).await;

	assert!(
		State.Pending.Read(|Snapshot| Snapshot.PendingDapRequests.contains(&5))
	);

	State.CancelPendingDapRequest(5).await;

	assert!(Cancelled.await.is_err());

	assert!(
		!State
			.Pending
			.Read(|Snapshot| Snapshot.PendingDapRequests.contains(&5))
	);

	// Re-registering the same sequence replaces and drops the old sender.
	let First = State.RegisterPendingDapRequest(7).await;

	let Second = State.RegisterPendingDapRequest(7).await;

	assert!(First.await.is_err(), "the replaced sender must be dropped");

	assert!(State.ResolvePendingDapRequest(7, &json!({ "ok": true })).await);

	assert_eq!(
		Second.await.expect("replacement delivered"),

		json!({ "ok": true })
	);

	// Resolving a request whose receiver was dropped reports no delivery.
	let Dropped = State.RegisterPendingDapRequest(8).await;

	drop(Dropped);

	assert!(!State.ResolvePendingDapRequest(8, &Message).await);

	assert!(
		State.Pending.Read(|Snapshot| Snapshot.PendingDapRequests.is_empty())
	);
}

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct as DebugState;
