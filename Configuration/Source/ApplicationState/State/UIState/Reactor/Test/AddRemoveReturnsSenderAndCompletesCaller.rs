//! # LibraryMountain::ApplicationState::State::UIState::Reactor::Test::AddRemoveReturnsSenderAndCompletesCaller: AddRemoveReturnsSenderAndCompletesCaller

#[test]
fn Fn() {

	let State = UIState::default();

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let (Sender, Receiver) = tokio::sync::oneshot::channel();

		State.AddPendingRequest("request-1".to_string(), Sender).await;

		assert!(State.Contains("request-1"));

		assert_eq!(State.Count(), 1);

		assert_eq!(State.GetPendingRequests(), vec!["request-1".to_string()]);

		let Removed = State.RemovePendingRequest("request-1").await;

		assert!(Removed.is_some());

		assert!(!State.Contains("request-1"));

		assert_eq!(State.Count(), 0);

		assert!(State.GetPendingRequests().is_empty());

		assert!(
			Removed
				.expect("pending sender")
				.send(Ok(json!({ "accepted": true })))
				.is_ok(),

			"the caller must still be awaiting the removed sender"
		);

		let Delivered = Receiver.await.expect("reply delivered");

		assert!(
			matches!(Delivered, Ok(Value) if Value == json!({ "accepted": true })),

			"removing must return the sender that completes its caller"
		);

		assert!(State.RemovePendingRequest("request-1").await.is_none());
	});
}

use serde_json::{Value, json};

use crate::ApplicationState::State::UIState::Struct as UIState;
