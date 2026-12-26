//! # LibraryMountain::IPC::ReactorConformance::State::UIState: pending-request reactor checks
//!
//! ## Contract
//!
//! - With `ReactorUIState`, exercises pending UI request insertion, sender
//!   replacement, removal, clearing and listing through the real `UIState`
//!   handle.
//! - Without it, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented semantics; the default non-reactor
//!   path is compiled out under this feature and is not compared in process.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `UIState` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorUIState")]
	{
		use tokio::sync::oneshot;

		use crate::{
			ApplicationState::State::UIState::Struct as UIState,
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		type Pending = Result<serde_json::Value, Common::Error::Common::Enum>;

		let Family = "UIState";

		let AddPending = "UIState::AddPendingRequest";

		let RemovePending = "UIState::RemovePendingRequest";

		let ClearAll = "UIState::ClearAll";

		let GetPending = "UIState::GetPendingRequests";

		Suite::new(
			"State::UIState",

			Family,

			vec![
				Verify("registers-ids-and-counts", AddPending, Family, || {
					let State = UIState::default();

					Run(async {
						for Id in ["a", "b", "c"] {
							let (Sender, _Receiver) =
								oneshot::channel::<Pending>();

							State
								.AddPendingRequest(Id.to_string(), Sender)
								.await;
						}

						assert_eq!(State.Count(), 3);

						assert!(State.Contains("a"));

						assert!(State.Contains("b"));

						assert!(State.Contains("c"));

						assert!(!State.Contains("missing"));

						let mut Ids = State.GetPendingRequests();

						Ids.sort();

						assert_eq!(
							Ids,

							vec![
								"a".to_string(),

								"b".to_string(),

								"c".to_string()
							]
						);
					});
				}),

				Verify("replace-drops-old-sender", AddPending, Family, || {
					let State = UIState::default();

					Run(async {
						let (SenderA, _ReceiverA) =
							oneshot::channel::<Pending>();

						State.AddPendingRequest("a".to_string(), SenderA).await;

						let (SenderB, ReceiverB) =
							oneshot::channel::<Pending>();

						State.AddPendingRequest("b".to_string(), SenderB).await;

						let (Replacement, _ReplacementReceiver) =
							oneshot::channel::<Pending>();

						State
							.AddPendingRequest("b".to_string(), Replacement)
							.await;

						assert_eq!(State.Count(), 2);

						assert!(
							ReceiverB.await.is_err(),

							"replaced sender must be dropped"
						);

						let mut Ids = State.GetPendingRequests();

						Ids.sort();

						assert_eq!(Ids, vec!["a".to_string(), "b".to_string()]);
					});
				}),

				Verify(
					"removes-present-and-absent",

					RemovePending,

					Family,

					|| {
						let State = UIState::default();

						Run(async {
							let (SenderA, _ReceiverA) =
								oneshot::channel::<Pending>();

							State
								.AddPendingRequest("a".to_string(), SenderA)
								.await;

							let (SenderB, _ReceiverB) =
								oneshot::channel::<Pending>();

							State
								.AddPendingRequest("b".to_string(), SenderB)
								.await;

							assert!(
								State.RemovePendingRequest("a").await.is_some()
							);

							assert_eq!(State.Count(), 1);

							assert!(!State.Contains("a"));

							assert!(State.Contains("b"));

							assert!(
								State
									.RemovePendingRequest("missing")
									.await
									.is_none()
							);

							assert_eq!(State.Count(), 1);

							assert_eq!(
								State.GetPendingRequests(),

								vec!["b".to_string()]
							);
						});
					},
				),

				Verify(
					"clear-all-drops-every-request",

					ClearAll,

					Family,

					|| {
						let State = UIState::default();

						Run(async {
							let (SenderA, _ReceiverA) =
								oneshot::channel::<Pending>();

							State
								.AddPendingRequest("a".to_string(), SenderA)
								.await;

							let (SenderB, _ReceiverB) =
								oneshot::channel::<Pending>();

							State
								.AddPendingRequest("b".to_string(), SenderB)
								.await;

							State.ClearAll().await;

							assert_eq!(State.Count(), 0);

							assert!(!State.Contains("a"));

							assert!(!State.Contains("b"));

							assert!(State.GetPendingRequests().is_empty());
						});
					},
				),

				Verify("listing-matches-count", GetPending, Family, || {
					let State = UIState::default();

					Run(async {
						for Id in ["x", "y"] {
							let (Sender, _Receiver) =
								oneshot::channel::<Pending>();

							State
								.AddPendingRequest(Id.to_string(), Sender)
								.await;
						}

						assert_eq!(
							State.GetPendingRequests().len(),

							State.Count()
						);

						assert_eq!(State.Count(), 2);
					});
				}),
			],
		)
	}

	#[cfg(not(feature = "ReactorUIState"))]
	{
		Unsupported("State::UIState", "UIState", "ReactorUIState")
	}
}
