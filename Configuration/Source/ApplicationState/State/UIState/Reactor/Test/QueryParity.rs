//! # LibraryMountain::ApplicationState::State::UIState::Reactor::Test::QueryParity: QueryParity

#[test]
fn Fn() {

	let State = UIState::default();

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let (SenderA, _ReceiverA) = tokio::sync::oneshot::channel();

		let (SenderB, ReceiverB) = tokio::sync::oneshot::channel();

		let (SenderC, _ReceiverC) = tokio::sync::oneshot::channel();

		State.AddPendingRequest("a".to_string(), SenderA).await;

		State.AddPendingRequest("b".to_string(), SenderB).await;

		State.AddPendingRequest("c".to_string(), SenderC).await;

		assert_eq!(State.Count(), 3);

		assert!(State.Contains("a"));

		assert!(State.Contains("b"));

		assert!(State.Contains("c"));

		assert!(!State.Contains("missing"));

		let mut IDs = State.GetPendingRequests();

		IDs.sort();

		assert_eq!(
			IDs,

			vec!["a".to_string(), "b".to_string(), "c".to_string()]
		);

		assert_eq!(State.Count(), State.GetPendingRequests().len());

		// Replacing an id keeps the count and id set unchanged and drops the
		// replaced sender.
		let (Replacement, _ReplacementReceiver) =
			tokio::sync::oneshot::channel();

		State.AddPendingRequest("b".to_string(), Replacement).await;

		assert_eq!(State.Count(), 3);

		let mut IDs = State.GetPendingRequests();

		IDs.sort();

		assert_eq!(
			IDs,

			vec!["a".to_string(), "b".to_string(), "c".to_string()]
		);

		assert!(ReceiverB.await.is_err(), "replaced sender must be dropped");

		// Removing one id drops it from every query.
		assert!(State.RemovePendingRequest("a").await.is_some());

		assert_eq!(State.Count(), 2);

		assert!(!State.Contains("a"));

		assert!(State.Contains("b"));

		assert!(State.Contains("c"));

		let mut IDs = State.GetPendingRequests();

		IDs.sort();

		assert_eq!(IDs, vec!["b".to_string(), "c".to_string()]);

		assert_eq!(State.Count(), State.GetPendingRequests().len());

		// Removing an absent id leaves every query unchanged.
		assert!(State.RemovePendingRequest("missing").await.is_none());

		assert_eq!(State.Count(), 2);

		let mut IDs = State.GetPendingRequests();

		IDs.sort();

		assert_eq!(IDs, vec!["b".to_string(), "c".to_string()]);

		State.ClearAll().await;

		assert_eq!(State.Count(), 0);

		assert!(!State.Contains("b"));

		assert!(!State.Contains("c"));

		assert!(State.GetPendingRequests().is_empty());

		assert_eq!(State.Count(), State.GetPendingRequests().len());
	});
}

use crate::ApplicationState::State::UIState::StateUIState as UIState;
