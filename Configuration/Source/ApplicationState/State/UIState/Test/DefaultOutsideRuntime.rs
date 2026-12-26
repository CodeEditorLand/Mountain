//! # LibraryMountain::ApplicationState::State::UIState::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// Default mode is synchronous and needs no Tokio runtime.
	let State = UIState::default();

	assert_eq!(State.Count(), 0);

	assert!(!State.Contains("missing"));

	assert!(State.GetPendingRequests().is_empty());

	let (Sender, Receiver) = tokio::sync::oneshot::channel();

	State.AddPendingRequest("sync-request".to_string(), Sender);

	assert!(State.Contains("sync-request"));

	assert_eq!(State.Count(), 1);

	assert_eq!(State.GetPendingRequests(), vec!["sync-request".to_string()]);

	let Removed = State.RemovePendingRequest("sync-request");

	assert!(Removed.is_some());

	assert!(!State.Contains("sync-request"));

	assert_eq!(State.Count(), 0);

	assert!(
		Removed
			.expect("pending sender")
			.send(Ok(serde_json::json!({ "ok": true })))
			.is_ok()
	);

	let Delivered = Receiver.blocking_recv().expect("reply delivered");

	assert!(
		matches!(Delivered, Ok(Value) if Value == serde_json::json!({ "ok": true }))
	);

	State.ClearAll();

	assert_eq!(State.Count(), 0);
}

use serde_json::Value;

use crate::ApplicationState::State::UIState::Struct as UIState;
