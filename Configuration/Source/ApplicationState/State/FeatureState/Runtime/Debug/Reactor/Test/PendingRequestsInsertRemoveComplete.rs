//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::Test::PendingRequestsInsertRemoveComplete: PendingRequestsInsertRemoveComplete

#[tokio::test]
async fn Fn() {

	let State = DebugState::default();

	// Sequence allocation starts at one and advances through the actor.
	assert_eq!(State.NextDAPSequence().await, 1);

	assert_eq!(State.NextDAPSequence().await, 2);

	assert_eq!(State.Pending.Read(|Snapshot| Snapshot.NextDAPSeq), 3);

	// Insert: the pending id is visible and the waiter is registered.
	let Seq = 10u64;

	assert!(
		State
			.Pending
			.Read(|Snapshot| Snapshot.PendingDAPRequests.contains(&Seq))
	);

	let Message = json!({
		"request_seq": Seq,
		"type": "response",
	});

	// Complete: resolving removes the id and delivers the response.
	assert!(State.ResolvePendingDAPRequest(Seq, &Message).await);

	assert_eq!(
		State
			.RegisterPendingDAPRequest(Seq)
			.await
			.await
			.expect("response delivered"),

		Message
	);

	assert!(!State.ResolvePendingDAPRequest(Seq, &Message).await);

	assert!(
		!State
			.Pending
			.Read(|Snapshot| Snapshot.PendingDAPRequests.contains(&Seq))
	);

	// Absent sequence reports no waiter.
	assert!(!State.ResolvePendingDAPRequest(999, &Message).await);

	// Cancel: removing drops the sender, so the waiter sees a closed channel.
	let Cancelled = State.RegisterPendingDAPRequest(5).await;

	assert!(
		State.Pending.Read(|Snapshot| Snapshot.PendingDAPRequests.contains(&5))
	);

	State.CancelPendingDAPRequest(5).await;

	assert!(Cancelled.await.is_err());

	assert!(
		!State
			.Pending
			.Read(|Snapshot| Snapshot.PendingDAPRequests.contains(&5))
	);

	// Re-registering the same sequence replaces and drops the old sender.
	let First = State.RegisterPendingDAPRequest(7).await;

	assert!(First.await.is_err(), "the replaced sender must be dropped");

	assert!(State.ResolvePendingDAPRequest(7, &json!({ "ok": true })).await);

	assert_eq!(
		State
			.RegisterPendingDAPRequest(7)
			.await
			.await
			.expect("replacement delivered"),

		json!({ "ok": true })
	);

	// Resolving a request whose receiver was dropped reports no delivery.
	let Dropped = State.RegisterPendingDAPRequest(8).await;

	drop(Dropped);

	assert!(!State.ResolvePendingDAPRequest(8, &Message).await);

	assert!(
		State.Pending.Read(|Snapshot| Snapshot.PendingDAPRequests.is_empty())
	);
}

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::DebugDebugStateRow as DebugState;
