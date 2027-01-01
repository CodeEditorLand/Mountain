//! # LibraryMountain::ApplicationState::State::UIState::Reactor::Test::ClearAllDropsAll: ClearAllDropsAll

#[test]
fn Fn() {

	let State = UIState::default();

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let (SenderA, ReceiverA) = tokio::sync::oneshot::channel();

		let (SenderB, ReceiverB) = tokio::sync::oneshot::channel();

		State.AddPendingRequest("a".to_string(), SenderA).await;

		State.AddPendingRequest("b".to_string(), SenderB).await;

		assert_eq!(State.Count(), 2);

		State.ClearAll().await;

		assert_eq!(State.Count(), 0);

		assert!(!State.Contains("a"));

		assert!(!State.Contains("b"));

		assert!(State.GetPendingRequests().is_empty());

		assert!(ReceiverA.await.is_err(), "clear must drop sender a");

		assert!(ReceiverB.await.is_err(), "clear must drop sender b");

		// Clearing an already-empty table is a no-op.
		State.ClearAll().await;

		assert_eq!(State.Count(), 0);
	});
}

use crate::ApplicationState::State::UIState::StateUIState as UIState;
