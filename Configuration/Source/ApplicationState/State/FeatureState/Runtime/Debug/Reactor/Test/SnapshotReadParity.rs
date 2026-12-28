//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::Test::SnapshotReadParity: SnapshotReadParity

#[tokio::test]
async fn Fn() {

	let State = DebugState::default();

	// Initial snapshots are empty and every absent-key read keeps its
	// default-mode shape.
	assert!(State.Sessions.Snapshot().DebugSessions.is_empty());

	assert!(State.Registry.Snapshot().DebugConfigurationProviders.is_empty());

	assert!(
		State.Pending.Read(|Snapshot| Snapshot.PendingDAPRequests.is_empty())
	);

	let Session = DebugSessionEntry {
		SessionID:"s".to_string(),

		DebugType:"node".to_string(),

		SideCarIdentifier:"cocoon-main".to_string(),

		StdinSender:None,

		ChildPID:Some(77),
	};

	let Breakpoint = BreakpointEntry {
		id:"b".to_string(),

		kind:"source".to_string(),

		uri:"file:///x.rs".to_string(),

		line:1,

		column:Some(1),

		enabled:true,

		raw:json!({ "id": "b", "line": 0 }),
	};

	State.RegisterDebugSession(Session.clone()).await.expect("session");

	State.RegisterDebugAdapterHandle("s", 5).await.expect("handle");

	State.AddBreakpoints(vec![Breakpoint.clone()]).await;

	State.SetActiveStackItem(Some(json!({ "sessionId": "s" }))).await;

	let Console = State.AppendDebugConsole("s", "console", "hello").await;

	State
		.RegisterDebugConfigurationProvider(
			"node".to_string(),

			1,

			"sidecar".to_string(),
		)
		.await
		.expect("provider");

	State
		.SetDebugConfigurationProviderCapabilities("node", true, true, false)
		.await
		.expect("capabilities");

	State
		.RegisterDebugAdapterDescriptorFactory(
			"node".to_string(),

			2,

			"sidecar".to_string(),
		)
		.await
		.expect("factory");

	State.SetProvidedConfigurations("node", vec![json!({ "name": "p" })]).await;

	State.SetResolvedConfiguration("node", json!({ "name": "r" })).await;

	let Seq = State.NextDAPSequence().await;

	let Receiver = State.RegisterPendingDAPRequest(Seq).await;

	// Session getters match the latest immutable session snapshot.
	{
		let Sessions = State.Sessions.Snapshot();

		assert_eq!(
			State.GetDebugSession("s").map(|Entry| Entry.SessionID),

			Sessions
				.DebugSessions
				.get("s")
				.map(|Entry| Entry.SessionID.clone())
		);

		assert_eq!(
			State.GetActiveDebugSessionID(),

			Sessions.ActiveDebugSessionID
		);

		assert_eq!(State.GetActiveStackItem(), Sessions.ActiveStackItem);

		assert_eq!(
			State.GetDebugAdapterHandle("s"),

			Sessions.DebugAdapterHandles.get("s").copied()
		);

		assert_eq!(
			State.GetDebugSessionIDByAdapterHandle(5),

			Some("s".to_string())
		);

		assert_eq!(
			State.GetBreakpoints(),

			Sessions
				.Breakpoints
				.values()
				.map(|Entry| Entry.raw.clone())
				.collect::<Vec<_>>()
		);

		assert_eq!(
			State.GetDebugConsole("s"),

			Sessions.DebugConsoles.get("s").cloned()
		);

		assert_eq!(
			Console,

			Sessions.DebugConsoles.get("s").cloned().expect("console")
		);

		assert_eq!(
			State.GetAllDebugConsoles(),

			Sessions.DebugConsoles.values().cloned().collect::<Vec<_>>()
		);

		let mut SessionKeys:Vec<String> =
			State.GetAllDebugSessions().into_keys().collect();

		SessionKeys.sort();

		assert_eq!(
			SessionKeys,

			Sessions.DebugSessions.keys().cloned().collect::<Vec<_>>()
		);

		assert!(State.GetDebugSession("missing").is_none());

		assert_eq!(State.GetDebugAdapterHandle("missing"), None);

		assert_eq!(State.GetDebugSessionIDByAdapterHandle(99), None);

		assert_eq!(State.GetDebugConsole("missing"), None);
	}

	// Registry getters match the latest immutable registry snapshot.
	{
		let Registry = State.Registry.Snapshot();

		assert_eq!(
			State
				.GetDebugConfigurationProvider("node")
				.map(|Provider| Provider.ProviderHandle),

			Registry
				.DebugConfigurationProviders
				.get("node")
				.map(|Provider| Provider.ProviderHandle)
		);

		assert_eq!(
			State
				.GetDebugConfigurationProviders("node")
				.iter()
				.map(|Provider| Provider.ProviderHandle)
				.collect::<Vec<_>>(),

			Registry
				.DebugConfigurationProviderLists
				.get("node")
				.expect("list")
				.iter()
				.map(|Provider| Provider.ProviderHandle)
				.collect::<Vec<_>>()
		);

		assert_eq!(
			State
				.GetDebugAdapterDescriptorFactory("node")
				.map(|Factory| Factory.FactoryHandle),

			Registry
				.DebugAdapterDescriptorFactories
				.get("node")
				.map(|Factory| Factory.FactoryHandle)
		);

		assert_eq!(
			State.GetProvidedConfigurations("node"),

			Registry
				.ProvidedConfigurations
				.get("node")
				.and_then(|Entry| Entry.as_array().cloned())
		);

		assert_eq!(
			State.GetResolvedConfiguration("node"),

			Registry.ResolvedConfigurations.get("node").cloned()
		);

		assert_eq!(
			State.GetAllDebugConfigurationProviders().len(),

			Registry.DebugConfigurationProviders.len()
		);

		assert_eq!(
			State.GetAllDebugAdapterDescriptorFactories().len(),

			Registry.DebugAdapterDescriptorFactories.len()
		);

		assert!(State.GetDebugConfigurationProvider("missing").is_none());

		assert!(State.GetDebugAdapterDescriptorFactory("missing").is_none());

		assert!(State.GetDebugConfigurationProviders("missing").is_empty());

		assert_eq!(State.GetProvidedConfigurations("missing"), None);

		assert_eq!(State.GetResolvedConfiguration("missing"), None);
	}

	// Pending snapshot tracks the registered id and the next sequence only.
	assert!(
		State
			.Pending
			.Read(|Snapshot| Snapshot.PendingDAPRequests.contains(&Seq))
	);

	assert_eq!(State.Pending.Read(|Snapshot| Snapshot.NextDAPSeq), 2);

	let Message = json!({ "request_seq": Seq, "type": "response" });

	assert!(State.ResolvePendingDAPRequest(Seq, &Message).await);

	assert_eq!(Receiver.await.expect("resolved"), Message);

	assert!(
		State.Pending.Read(|Snapshot| Snapshot.PendingDAPRequests.is_empty())
	);

	assert_eq!(State.Pending.Read(|Snapshot| Snapshot.NextDAPSeq), 2);

	// A stale snapshot taken before a write stays immutable.
	let Before = State.Sessions.Snapshot();

	State.RemoveBreakpoints(&["b".to_string()]).await;

	assert_eq!(Before.Breakpoints.len(), 1);

	assert!(State.GetBreakpoints().is_empty());
}

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::Debug::{
	BreakpointEntry::Struct as BreakpointEntry,
	DebugSessionEntry::Struct as DebugSessionEntry,
	DebugState::Struct as DebugState,
};
