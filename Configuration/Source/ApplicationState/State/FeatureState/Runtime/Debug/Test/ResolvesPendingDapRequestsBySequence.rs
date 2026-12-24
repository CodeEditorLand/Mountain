//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::Test::ResolvesPendingDapRequestsBySequence: resolves_pending_dap_requests_by_sequence

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct as DebugState;

/// Pending DAP requests resolve by sequence and unknown sequences report
/// no waiter.
#[tokio::test]
async fn resolves_pending_dap_requests_by_sequence() {
	let State = DebugState::default();

	let Seq = State.NextDapSequence();

	assert_eq!(Seq, 1);

	let Receiver = State.RegisterPendingDapRequest(Seq);

	let Message = serde_json::json!({
		"request_seq": Seq,
		"type": "response"
	});

	assert!(State.ResolvePendingDapRequest(Seq, &Message));

	assert_eq!(Receiver.await.expect("resolved"), Message);

	assert!(!State.ResolvePendingDapRequest(Seq, &Message));

	assert!(!State.ResolvePendingDapRequest(99, &Message));

	let Cancelled = State.RegisterPendingDapRequest(5);

	State.CancelPendingDapRequest(5);

	assert!(Cancelled.await.is_err());
}
