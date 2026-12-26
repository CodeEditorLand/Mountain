//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::Test::ResolvesPendingDapRequestsBySequence: resolves_pending_dap_requests_by_sequence

/// Pending DAP requests resolve by sequence and unknown sequences report
/// no waiter.
#[tokio::test]
async fn resolves_pending_dap_requests_by_sequence() {

	let State = DebugState::default();

	#[cfg(not(feature = "ReactorDebug"))]
	let Seq = State.NextDapSequence();

	#[cfg(feature = "ReactorDebug")]
	let Seq = State.NextDapSequence().await;

	assert_eq!(Seq, 1);

	let Message = serde_json::json!({
		"request_seq": Seq,
		"type": "response"
	});

	#[cfg(not(feature = "ReactorDebug"))]
	let ResolvedFirst = State.ResolvePendingDapRequest(Seq, &Message);

	#[cfg(feature = "ReactorDebug")]
	let ResolvedFirst = State.ResolvePendingDapRequest(Seq, &Message).await;

	assert!(ResolvedFirst);

	#[cfg(not(feature = "ReactorDebug"))]
	let Receiver = State.RegisterPendingDapRequest(Seq);

	#[cfg(feature = "ReactorDebug")]
	let Receiver = State.RegisterPendingDapRequest(Seq).await;

	assert_eq!(Receiver.await.expect("resolved"), Message);

	#[cfg(not(feature = "ReactorDebug"))]
	let ResolvedAgain = State.ResolvePendingDapRequest(Seq, &Message);

	#[cfg(feature = "ReactorDebug")]
	let ResolvedAgain = State.ResolvePendingDapRequest(Seq, &Message).await;

	assert!(!ResolvedAgain);

	#[cfg(not(feature = "ReactorDebug"))]
	let ResolvedUnknown = State.ResolvePendingDapRequest(99, &Message);

	#[cfg(feature = "ReactorDebug")]
	let ResolvedUnknown = State.ResolvePendingDapRequest(99, &Message).await;

	assert!(!ResolvedUnknown);

	#[cfg(not(feature = "ReactorDebug"))]
	let Cancelled = State.RegisterPendingDapRequest(5);

	#[cfg(feature = "ReactorDebug")]
	let Cancelled = State.RegisterPendingDapRequest(5).await;

	#[cfg(not(feature = "ReactorDebug"))]
	State.CancelPendingDapRequest(5);

	#[cfg(feature = "ReactorDebug")]
	State.CancelPendingDapRequest(5).await;

	assert!(Cancelled.await.is_err());
}

use std::{
	collections::HashMap,
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
};

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct as DebugState,
	dev_log,
};
