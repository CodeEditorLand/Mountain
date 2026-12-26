//! # LibraryMountain::IPC::ReactorConformance::State::Debug: debug-state reactor checks
//!
//! ## Contract
//!
//! - With `ReactorDebug`, exercises breakpoints, debug-session focus and
//!   promotion, DAP sequence allocation, pending DAP request resolution and
//!   cancellation, and debug-console appends through the real `DebugState`
//!   handle.
//! - Without it, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented semantics; the default non-reactor
//!   path is compiled out under this feature and is not compared in process.
//! - Adapter handles, provider registrations and configuration resolution are
//!   covered by the existing reactor tests and are not duplicated here.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `Debug` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorDebug")]
	{
		use serde_json::json;

		use crate::{
			ApplicationState::State::FeatureState::Runtime::Debug::{
				BreakpointEntry::Struct as BreakpointEntry,
				DebugSessionEntry::Struct as DebugSessionEntry,
				DebugState::Struct as DebugState,
			},
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Family = "Debug";

		let AddBreakpoints = "Debug::AddBreakpoints";

		let RegisterSession = "Debug::RegisterDebugSession";

		let NextSequence = "Debug::NextDapSequence";

		let RegisterPending = "Debug::RegisterPendingDapRequest";

		let CancelPending = "Debug::CancelPendingDapRequest";

		let AppendConsole = "Debug::AppendDebugConsole";

		let Session = |ID:&str, DebugType:&str| {
			DebugSessionEntry {
				SessionID:ID.to_string(),

				DebugType:DebugType.to_string(),

				SideCarIdentifier:"cocoon-main".to_string(),

				StdinSender:None,

				ChildPID:None,
			}
		};

		Suite::new(
			"State::Debug",

			Family,

			vec![
				Verify(
					"breakpoints-replace-by-id-and-sort",

					AddBreakpoints,

					Family,

					|| {
						let State = DebugState::default();

						let Bp1 = BreakpointEntry {
							id:"bp-1".to_string(),

							kind:"source".to_string(),

							uri:"file:///one.rs".to_string(),

							line:3,

							column:Some(2),

							enabled:true,

							raw:json!({ "id": "bp-1", "line": 2 }),
						};

						let Bp2 = BreakpointEntry {
							id:"bp-2".to_string(),

							kind:"function".to_string(),

							uri:String::new(),

							line:0,

							column:None,

							enabled:false,

							raw:json!({ "functionName": "main", "id": "bp-2" }),
						};

						Run(async {
							State
								.AddBreakpoints(vec![Bp2.clone(), Bp1.clone()])
								.await;

							assert_eq!(
								State.GetBreakpoints(),

								vec![Bp1.raw.clone(), Bp2.raw.clone()]
							);

							let mut Bp1Replacement = Bp1.clone();

							Bp1Replacement.raw =
								json!({ "id": "bp-1", "line": 9 });

							State
								.AddBreakpoints(vec![Bp1Replacement.clone()])
								.await;

							assert_eq!(
								State.GetBreakpoints(),

								vec![
									Bp1Replacement.raw.clone(),

									Bp2.raw.clone()
								]
							);

							State
								.RemoveBreakpoints(&["absent".to_string()])
								.await;

							assert_eq!(State.GetBreakpoints().len(), 2);

							State
								.RemoveBreakpoints(&["bp-1".to_string()])
								.await;

							assert_eq!(
								State.GetBreakpoints(),

								vec![Bp2.raw.clone()]
							);
						});
					},
				),

				Verify(
					"session-focus-promotion-and-unregister",

					RegisterSession,

					Family,

					|| {
						let State = DebugState::default();

						let SessionA = Session("session-a", "node");

						let SessionB = Session("session-b", "chrome");

						Run(async {
							State
								.RegisterDebugSession(SessionA.clone())
								.await
								.expect("registered");

							assert_eq!(
								State.GetActiveDebugSessionID().as_deref(),

								Some("session-a")
							);

							assert_eq!(
								State
									.GetDebugSession("session-a")
									.map(|Session| Session.SessionID),

								Some("session-a".to_string())
							);

							assert!(State.GetDebugSession("missing").is_none());

							let StackA = json!({
								"kind": "thread",
								"sessionId": "session-a"
							});

							State
								.SetActiveStackItem(Some(StackA.clone()))
								.await;

							assert_eq!(
								State.GetActiveStackItem(),

								Some(StackA.clone())
							);

							// Registering focuses the new session and clears
							// the stack item.
							State
								.RegisterDebugSession(SessionB.clone())
								.await
								.expect("registered");

							assert_eq!(
								State.GetActiveDebugSessionID().as_deref(),

								Some("session-b")
							);

							assert_eq!(State.GetActiveStackItem(), None);

							// Unregistering the focused session promotes the
							// first remaining session id in sorted order.
							let RemovedB =
								State.UnregisterDebugSession("session-b").await;

							assert_eq!(
								RemovedB.map(|Session| Session.SessionID),

								Some("session-b".to_string())
							);

							assert_eq!(
								State.GetActiveDebugSessionID().as_deref(),

								Some("session-a")
							);

							assert!(
								State.GetDebugSession("session-b").is_none()
							);

							State
								.UnregisterDebugSession("session-a")
								.await
								.expect("removed");

							assert_eq!(State.GetActiveDebugSessionID(), None);

							assert!(
								State
									.UnregisterDebugSession("missing")
									.await
									.is_none()
							);
						});
					},
				),

				Verify(
					"dap-sequence-starts-at-one",

					NextSequence,

					Family,

					|| {
						let State = DebugState::default();

						Run(async {
							assert_eq!(State.NextDapSequence().await, 1);

							assert_eq!(State.NextDapSequence().await, 2);

							assert_eq!(
								State
									.Pending
									.Read(|Snapshot| Snapshot.NextDapSeq),

								3
							);
						});
					},
				),

				Verify(
					"pending-resolve-delivers-and-removes",

					RegisterPending,

					Family,

					|| {
						let State = DebugState::default();

						Run(async {
							let Seq = 10u64;

							let Receiver =
								State.RegisterPendingDapRequest(Seq).await;

							assert!(State.Pending.Read(|Snapshot| {
								Snapshot.PendingDapRequests.contains(&Seq)
							}));

							let Message = json!({
								"request_seq": Seq,
								"type": "response",
							});

							assert!(
								State
									.ResolvePendingDapRequest(Seq, &Message)
									.await
							);

							assert_eq!(
								Receiver.await.expect("response delivered"),

								Message
							);

							assert!(
								!State
									.ResolvePendingDapRequest(Seq, &Message)
									.await
							);

							assert!(!State.Pending.Read(|Snapshot| {
								Snapshot.PendingDapRequests.contains(&Seq)
							}));

							assert!(
								!State
									.ResolvePendingDapRequest(999, &Message)
									.await
							);
						});
					},
				),

				Verify(
					"cancel-closes-waiter-and-replace-drops-old",

					CancelPending,

					Family,

					|| {
						let State = DebugState::default();

						Run(async {
							let Cancelled =
								State.RegisterPendingDapRequest(5).await;

							State.CancelPendingDapRequest(5).await;

							assert!(Cancelled.await.is_err());

							assert!(!State.Pending.Read(|Snapshot| {
								Snapshot.PendingDapRequests.contains(&5)
							}));

							let First =
								State.RegisterPendingDapRequest(7).await;

							let Second =
								State.RegisterPendingDapRequest(7).await;

							assert!(
								First.await.is_err(),

								"the replaced sender must be dropped"
							);

							assert!(
								State
									.ResolvePendingDapRequest(
										7,

										&json!({ "ok": true })
									)
									.await
							);

							assert_eq!(
								Second.await.expect("replacement delivered"),

								json!({ "ok": true })
							);

							// Resolving a request whose receiver was dropped
							// reports no delivery.
							let Dropped =
								State.RegisterPendingDapRequest(8).await;

							drop(Dropped);

							assert!(
								!State
									.ResolvePendingDapRequest(
										8,

										&json!({ "type": "response" })
									)
									.await
							);
						});
					},
				),

				Verify(
					"console-appends-per-session",

					AppendConsole,

					Family,

					|| {
						let State = DebugState::default();

						Run(async {
							let One = State
								.AppendDebugConsole("s1", "console", "one")
								.await;

							assert_eq!(
								One,

								json!({
									"lines": [
										{ "category": "console", "output": "one" }
									],
									"sessionId": "s1",
								})
							);

							let Two = State
								.AppendDebugConsole("s1", "stderr", "two")
								.await;

							assert_eq!(
								Two,

								json!({
									"lines": [
										{ "category": "console", "output": "one" },
										{ "category": "stderr", "output": "two" },
									],
									"sessionId": "s1",
								})
							);

							assert_eq!(
								State.GetDebugConsole("s1"),

								Some(Two.clone())
							);

							assert_eq!(State.GetDebugConsole("missing"), None);

							assert!(State.GetAllDebugConsoles().contains(&Two));
						});
					},
				),
			],
		)
	}

	#[cfg(not(feature = "ReactorDebug"))]
	{
		Unsupported("State::Debug", "Debug", "ReactorDebug")
	}
}
