//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::Test::BreakpointAndSessionOperations: BreakpointAndSessionOperations

#[tokio::test]
async fn Fn() {

	let State = DebugState::default();

	// Breakpoints: insert replaces by id and reads return raw payloads in key
	// order; removing an absent id is a no-op.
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

	State.AddBreakpoints(vec![Bp2.clone(), Bp1.clone()]).await;

	assert_eq!(State.GetBreakpoints(), vec![Bp1.raw.clone(), Bp2.raw.clone()]);

	let mut Bp1Replacement = Bp1.clone();

	Bp1Replacement.raw = json!({ "id": "bp-1", "line": 9 });

	State.AddBreakpoints(vec![Bp1Replacement.clone()]).await;

	assert_eq!(
		State.GetBreakpoints(),

		vec![Bp1Replacement.raw.clone(), Bp2.raw.clone()]
	);

	State.RemoveBreakpoints(&["absent".to_string()]).await;

	assert_eq!(State.GetBreakpoints().len(), 2);

	State.RemoveBreakpoints(&["bp-1".to_string()]).await;

	assert_eq!(State.GetBreakpoints(), vec![Bp2.raw.clone()]);

	// Sessions: registering focuses the new session and clears the stack
	// item; unregistering the focused session promotes the first remaining
	// session id in sorted order and clears a stack item it owns.
	let SessionA = DebugSessionEntry {
		SessionID:"session-a".to_string(),

		DebugType:"node".to_string(),

		SideCarIdentifier:"cocoon-main".to_string(),

		StdinSender:None,

		ChildPID:Some(101),
	};

	let SessionB = DebugSessionEntry {
		SessionID:"session-b".to_string(),

		DebugType:"chrome".to_string(),

		SideCarIdentifier:"cocoon-b".to_string(),

		StdinSender:None,

		ChildPID:None,
	};

	let SessionC = DebugSessionEntry {
		SessionID:"session-c".to_string(),

		DebugType:"python".to_string(),

		SideCarIdentifier:"cocoon-c".to_string(),

		StdinSender:None,

		ChildPID:Some(303),
	};

	State.RegisterDebugSession(SessionA.clone()).await.expect("registered");

	assert_eq!(State.GetActiveDebugSessionID().as_deref(), Some("session-a"));

	assert_eq!(
		State.GetDebugSession("session-a").map(|Session| Session.SessionID),

		Some("session-a".to_string())
	);

	assert!(State.GetDebugSession("missing").is_none());

	let StackA = json!({ "kind": "thread", "sessionId": "session-a" });

	State.SetActiveStackItem(Some(StackA.clone())).await;

	assert_eq!(State.GetActiveStackItem(), Some(StackA.clone()));

	State.RegisterDebugSession(SessionB.clone()).await.expect("registered");

	assert_eq!(State.GetActiveDebugSessionID().as_deref(), Some("session-b"));

	assert_eq!(State.GetActiveStackItem(), None);

	let StackB = json!({ "kind": "stackFrame", "sessionId": "session-b" });

	State.SetActiveStackItem(Some(StackB.clone())).await;

	State.SetActiveDebugSession(Some("session-a".to_string())).await;

	assert_eq!(State.GetActiveDebugSessionID().as_deref(), Some("session-a"));

	assert_eq!(State.GetActiveStackItem(), Some(StackB.clone()));

	assert_eq!(
		State.ClearActiveDebugSession("session-b").await.as_deref(),

		Some("session-a")
	);

	assert_eq!(State.GetActiveDebugSessionID().as_deref(), Some("session-a"));

	assert_eq!(State.ClearActiveDebugSession("session-a").await, None);

	assert_eq!(State.GetActiveDebugSessionID(), None);

	State.SetActiveDebugSession(Some("session-a".to_string())).await;

	let RemovedB = State.UnregisterDebugSession("session-b").await;

	assert_eq!(
		RemovedB.map(|Session| Session.SessionID),

		Some("session-b".to_string())
	);

	assert_eq!(State.GetActiveDebugSessionID().as_deref(), Some("session-a"));

	assert_eq!(State.GetActiveStackItem(), None);

	assert!(State.GetDebugSession("session-b").is_none());

	State.UnregisterDebugSession("session-a").await.expect("removed");

	assert_eq!(State.GetActiveDebugSessionID(), None);

	assert!(State.UnregisterDebugSession("missing").await.is_none());

	State.RegisterDebugSession(SessionC.clone()).await.expect("registered");

	State.RegisterDebugSession(SessionA.clone()).await.expect("registered");

	State.RegisterDebugSession(SessionB.clone()).await.expect("registered");

	assert_eq!(State.GetActiveDebugSessionID().as_deref(), Some("session-b"));

	let StackA2 = json!({ "sessionId": "session-a" });

	State.SetActiveStackItem(Some(StackA2.clone())).await;

	assert!(State.UnregisterDebugSession("session-c").await.is_some());

	assert_eq!(State.GetActiveDebugSessionID().as_deref(), Some("session-b"));

	assert_eq!(State.GetActiveStackItem(), Some(StackA2.clone()));

	assert!(State.UnregisterDebugSession("session-b").await.is_some());

	assert_eq!(State.GetActiveDebugSessionID().as_deref(), Some("session-a"));

	assert_eq!(State.GetActiveStackItem(), Some(StackA2.clone()));

	assert!(State.UnregisterDebugSession("session-a").await.is_some());

	assert_eq!(State.GetActiveDebugSessionID(), None);

	assert_eq!(State.GetActiveStackItem(), None);

	// Adapter handles: register, read, reverse lookup (last key in sorted
	// order wins) and unregister.
	State.RegisterDebugAdapterHandle("s1", 7).await.expect("handle");

	State.RegisterDebugAdapterHandle("s2", 9).await.expect("handle");

	State.RegisterDebugAdapterHandle("s3", 7).await.expect("handle");

	assert_eq!(State.GetDebugAdapterHandle("s1"), Some(7));

	assert_eq!(State.GetDebugAdapterHandle("missing"), None);

	assert_eq!(
		State.GetDebugSessionIDByAdapterHandle(7),

		Some("s3".to_string())
	);

	assert_eq!(
		State.GetDebugSessionIDByAdapterHandle(9),

		Some("s2".to_string())
	);

	assert_eq!(State.GetDebugSessionIDByAdapterHandle(1), None);

	assert_eq!(State.UnregisterDebugAdapterHandle("s1").await, Some(7));

	assert_eq!(State.UnregisterDebugAdapterHandle("s1").await, None);

	assert_eq!(State.GetDebugAdapterHandle("s1"), None);

	assert_eq!(
		State.GetDebugSessionIDByAdapterHandle(7),

		Some("s3".to_string())
	);

	// Consoles: appends grow one session buffer and all-console reads follow
	// session-id key order.
	let ConsoleOne = State.AppendDebugConsole("s1", "console", "one").await;

	assert_eq!(
		ConsoleOne,

		json!({
			"lines": [{ "category": "console", "output": "one" }],
			"sessionId": "s1",
		})
	);

	let ConsoleTwo = State.AppendDebugConsole("s1", "stderr", "two").await;

	assert_eq!(
		ConsoleTwo,

		json!({
			"lines": [
				{ "category": "console", "output": "one" },
				{ "category": "stderr", "output": "two" },
			],
			"sessionId": "s1",
		})
	);

	assert_eq!(State.GetDebugConsole("s1"), Some(ConsoleTwo.clone()));

	assert_eq!(State.GetDebugConsole("missing"), None);

	let ConsoleS0 = State.AppendDebugConsole("s0", "console", "zero").await;

	assert_eq!(State.GetAllDebugConsoles(), vec![ConsoleS0, ConsoleTwo]);
}

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::Debug::{
	BreakpointEntry::Struct as BreakpointEntry,
	DebugSessionEntry::Struct as DebugSessionEntry,
	DebugState::Struct as DebugState,
};
