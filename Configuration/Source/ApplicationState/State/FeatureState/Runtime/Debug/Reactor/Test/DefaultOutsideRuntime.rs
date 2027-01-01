//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// `default()` must be valid outside a Tokio runtime: the handles start
	// with empty snapshots and spawn no actor task.
	let State = DebugState::default();

	assert_eq!(State.GetActiveDebugSessionID(), None);

	assert_eq!(State.GetActiveStackItem(), None);

	assert!(State.GetBreakpoints().is_empty());

	assert!(State.GetAllDebugSessions().is_empty());

	assert!(State.GetAllDebugConsoles().is_empty());

	assert!(State.GetAllDebugConfigurationProviders().is_empty());

	assert!(State.GetAllDebugAdapterDescriptorFactories().is_empty());

	assert!(State.GetDebugConfigurationProviders("missing").is_empty());

	assert!(State.GetDebugSession("missing").is_none());

	assert!(State.GetDebugConfigurationProvider("missing").is_none());

	assert!(State.GetDebugAdapterDescriptorFactory("missing").is_none());

	assert_eq!(State.GetDebugAdapterHandle("missing"), None);

	assert_eq!(State.GetDebugSessionIDByAdapterHandle(0), None);

	assert_eq!(State.GetDebugConsole("missing"), None);

	assert_eq!(State.GetProvidedConfigurations("missing"), None);

	assert_eq!(State.GetResolvedConfiguration("missing"), None);

	assert!(State.Sessions.Snapshot().DebugSessions.is_empty());

	assert!(State.Registry.Snapshot().DebugConfigurationProviders.is_empty());

	assert!(
		State.Pending.Read(|Snapshot| Snapshot.PendingDAPRequests.is_empty())
	);

	assert_eq!(State.Pending.Read(|Snapshot| Snapshot.NextDAPSeq), 1);
}

use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::DebugDebugStateRow as DebugState;
