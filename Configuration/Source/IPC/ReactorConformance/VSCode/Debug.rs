//! # LibraryMountain::IPC::ReactorConformance::VSCode::Debug: VS Code debug breakpoint and session-state oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::Debug`.
//! - With `ReactorDebug`, exercises the real `DebugState` breakpoint store
//!   (`AddBreakpoints`, `RemoveBreakpoints`, `GetBreakpoints`) and session
//!   registry (`RegisterDebugSession`, `GetDebugSession`,
//!   `GetAllDebugSessions`) against expectations taken from
//!   `Dependency/Microsoft/Dependency/Editor/src/vs/workbench/contrib/debug/
//!   test/browser/breakpoints.test.ts` (simple add/list, toggling, two-file
//!   updates and remove-all cases), `workbench/contrib/debug/test/browser/
//!   callStack.test.ts` (session replacement leaves one session) and
//!   `workbench/contrib/debug/common/debugModel.ts` (`getSession`,
//!   `getSessions`, `addSession` de-duplication), cited per check.
//! - Without `ReactorDebug`, the suite holds one `Unsupported` check naming the
//!   missing feature.
//!
//! ## Limits
//!
//! - VS Code's `DebugModel` keeps typed breakpoint objects (`SourceBreakpoint`,
//!   `FunctionBreakpoint`, ...) with conditions, hit counts, enabled state and
//!   change events. Mountain's store keeps the raw IPC payload keyed by id and
//!   returns those payloads from `GetBreakpoints`; the checks assert payload
//!   round-trip, per-id replacement and removal, not VS Code's typed getters,
//!   filters, deduplication by source location or change events.
//! - `GetBreakpoints` returns payloads in map-key order; checks compare
//!   membership and counts rather than assuming insertion order.
//! - VS Code's `addSession` filters inactive sessions and keeps child sessions
//!   beside their parent (`debugModel.ts:1547-1600`). Mountain's registry is a
//!   flat id-keyed map of live sessions, so the session check covers lookup by
//!   id and same-id replacement only.
//! - Adapter factories, configuration providers, pending DAP requests, active
//!   session focus and debug console buffers are other `DebugState` surfaces
//!   and are not encoded in this suite.
//! - Each check uses a fresh `DebugState::default()` and synthetic ids. No
//!   debug adapter, DAP message or sidecar is created.

use Reactor::Conformance::{Check, Suite};

/// Builds the `VSCode::Debug` behavioural suite.
pub fn Fn() -> Suite {
	let Family = "VSCode::Debug";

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

		let Breakpoints = "VSCode::Debug::Breakpoints";

		let Sessions = "VSCode::Debug::Sessions";

		let mut Checks:Vec<Check> = Vec::new();

		let SourceBreakpoint = |Identifier:&str,

		                        Line:u64,

		                        Enabled:bool,

		                        Raw:serde_json::Value|
		 -> BreakpointEntry {
			BreakpointEntry {
				id:Identifier.to_string(),

				kind:"source".to_string(),

				uri:"file:///myfolder/myfile.js".to_string(),

				line:Line,

				column:None,

				enabled:Enabled,

				raw:Raw,
			}
		};

		// Oracle: breakpoints.test.ts:65-70 (`simple`: two source breakpoints
		// are added and `getBreakpoints().length` is 2) and :337-349 (`function
		// breakpoints`: function breakpoints are listed alongside source
		// breakpoints and keep their updated name).
		Checks.push(Verify(
			"add-and-list-breakpoints",
			Breakpoints,
			Family,
			|| {
				let State = DebugState::default();

				assert!(State.GetBreakpoints().is_empty());

				let Source = json!({
					"enabled":true,
					"id":"bp-1",
					"lineNumber":5,
					"uri":"file:///myfolder/myfile.js"
				});

				let Function = json!({
					"enabled":true,
					"functionName":"fooUpdated",
					"id":"bp-2"
				});

				Run(async {
					State
						.AddBreakpoints(vec![
							SourceBreakpoint("bp-1", 5, true, Source.clone()),
							BreakpointEntry {
								id:"bp-2".to_string(),
								kind:"function".to_string(),
								uri:String::new(),
								line:0,
								column:None,
								enabled:true,
								raw:Function.clone(),
							},
						])
						.await;

					let Stored = State.GetBreakpoints();

					assert_eq!(Stored.len(), 2);

					assert!(Stored.contains(&Source));

					assert!(Stored.contains(&Function));
				});
			},
		));

		// Oracle: breakpoints.test.ts:103-113 (`toggling`: three breakpoints
		// are added, one is removed and `getBreakpoints().length` drops from 3
		// to 2) and :167-180 (`conditions`: a breakpoint carrying a condition
		// is listed with that condition, and removing the listed breakpoints
		// leaves none).
		Checks.push(Verify(
			"remove-one-breakpoint-by-id",
			Breakpoints,
			Family,
			|| {
				let State = DebugState::default();

				let First = json!({
					"enabled":true,
					"id":"bp-1",
					"lineNumber":5
				});

				let Second = json!({
					"enabled":false,
					"id":"bp-2",
					"lineNumber":10
				});

				let Conditional = json!({
					"condition":"i < 5",
					"enabled":true,
					"hitCondition":"17",
					"id":"bp-3",
					"lineNumber":12
				});

				Run(async {
					State
						.AddBreakpoints(vec![
							SourceBreakpoint("bp-1", 5, true, First.clone()),
							SourceBreakpoint("bp-2", 10, false, Second.clone()),
							SourceBreakpoint(
								"bp-3",
								12,
								true,
								Conditional.clone(),
							),
						])
						.await;

					assert_eq!(State.GetBreakpoints().len(), 3);

					assert!(State.GetBreakpoints().contains(&Conditional));

					State.RemoveBreakpoints(&["bp-3".to_string()]).await;

					let Remaining = State.GetBreakpoints();

					assert_eq!(Remaining.len(), 2);

					assert!(!Remaining.contains(&Conditional));

					assert!(Remaining.contains(&First));

					assert!(Remaining.contains(&Second));

					// Removing an id that is not stored is silently skipped.
					State.RemoveBreakpoints(&["bp-missing".to_string()]).await;

					assert_eq!(State.GetBreakpoints().len(), 2);
				});
			},
		));

		// Oracle: breakpoints.test.ts:136-150 (`two files`: updating the
		// breakpoint with the first id changes its `lineNumber` to 100 while
		// the model still reports one changed breakpoint, not an added one).
		Checks.push(Verify(
			"replacing-breakpoint-id-updates-payload",
			Breakpoints,
			Family,
			|| {
				let State = DebugState::default();

				let Before = json!({
					"enabled":true,
					"id":"bp-1",
					"lineNumber":5
				});

				let After = json!({
					"enabled":true,
					"id":"bp-1",
					"lineNumber":100
				});

				Run(async {
					State
						.AddBreakpoints(vec![SourceBreakpoint(
							"bp-1", 5, true, Before,
						)])
						.await;

					State
						.AddBreakpoints(vec![SourceBreakpoint(
							"bp-1",
							100,
							true,
							After.clone(),
						)])
						.await;

					let Stored = State.GetBreakpoints();

					assert_eq!(Stored.len(), 1);

					assert_eq!(Stored[0], After);
				});
			},
		));

		// Oracle: breakpoints.test.ts:167-180 (`conditions`: after
		// `removeBreakpoints(model.getBreakpoints())`,
		// `getBreakpoints().length` is 0).
		Checks.push(Verify(
			"remove-all-breakpoints",
			Breakpoints,
			Family,
			|| {
				let State = DebugState::default();

				Run(async {
					State
						.AddBreakpoints(vec![
							SourceBreakpoint(
								"bp-1",
								5,
								true,
								json!({ "id":"bp-1" }),
							),
							SourceBreakpoint(
								"bp-2",
								10,
								true,
								json!({ "id":"bp-2" }),
							),
						])
						.await;

					assert_eq!(State.GetBreakpoints().len(), 2);

					State
						.RemoveBreakpoints(&[
							"bp-1".to_string(),
							"bp-2".to_string(),
						])
						.await;

					assert!(State.GetBreakpoints().is_empty());
				});
			},
		));

		// Oracle: debugModel.ts:1540-1545 (`getSession(sessionId)` finds the
		// session by id and returns undefined for an absent id), :1570-1575
		// (`addSession` removes any existing session with the same id so a
		// re-initialized session is de-duplicated) and
		// callStack.test.ts:440-451 (adding a replacement session leaves
		// exactly the replacement in `getSessions(true)`).
		Checks.push(Verify(
			"sessions-register-lookup-and-dedupe",
			Sessions,
			Family,
			|| {
				let State = DebugState::default();

				assert!(State.GetAllDebugSessions().is_empty());

				assert!(State.GetDebugSession("session-a").is_none());

				Run(async {
					State
						.RegisterDebugSession(DebugSessionEntry {
							SessionID:"session-a".to_string(),
							DebugType:"node".to_string(),
							SideCarIdentifier:"cocoon-a".to_string(),
							StdinSender:None,
							ChildPID:Some(1234),
						})
						.await
						.expect("register session a");

					State
						.RegisterDebugSession(DebugSessionEntry {
							SessionID:"session-b".to_string(),
							DebugType:"chrome".to_string(),
							SideCarIdentifier:"cocoon-b".to_string(),
							StdinSender:None,
							ChildPID:Some(4321),
						})
						.await
						.expect("register session b");

					assert_eq!(State.GetAllDebugSessions().len(), 2);

					let SessionA =
						State.GetDebugSession("session-a").expect("session a");

					assert_eq!(SessionA.DebugType, "node");

					assert_eq!(SessionA.SideCarIdentifier, "cocoon-a");

					assert_eq!(SessionA.ChildPID, Some(1234));

					assert_eq!(
						State
							.GetDebugSession("session-b")
							.expect("session b")
							.DebugType,
						"chrome"
					);

					// Re-registering the same id replaces the entry rather
					// than duplicating the session.
					State
						.RegisterDebugSession(DebugSessionEntry {
							SessionID:"session-a".to_string(),
							DebugType:"pwa-node".to_string(),
							SideCarIdentifier:"cocoon-a".to_string(),
							StdinSender:None,
							ChildPID:Some(5678),
						})
						.await
						.expect("replace session a");

					let All = State.GetAllDebugSessions();

					assert_eq!(All.len(), 2);

					let Replaced = State
						.GetDebugSession("session-a")
						.expect("replaced session a");

					assert_eq!(Replaced.DebugType, "pwa-node");

					assert_eq!(Replaced.ChildPID, Some(5678));

					assert_eq!(
						State
							.GetDebugSession("session-b")
							.expect("session b")
							.DebugType,
						"chrome"
					);
				});
			},
		));

		Suite::new("VSCode::Debug", Family, Checks)
	}

	#[cfg(not(feature = "ReactorDebug"))]
	{
		Suite::new(
			"VSCode::Debug",
			Family,
			vec![Check::Unsupported(
				"VSCode::Debug::Breakpoints/feature-off",
				"VSCode::Debug::Breakpoints",
				Family,
				"ReactorDebug not compiled: no debug state reactor is available to exercise",
			)],
		)
	}
}
