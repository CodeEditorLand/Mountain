//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::Test::ProviderOperations: ProviderOperations

#[tokio::test]
async fn Fn() {

	let State = DebugState::default();

	// Configuration providers: latest per type plus ordered per-type list.
	State
		.RegisterDebugConfigurationProvider(
			"node".to_string(),

			10,

			"sidecar-a".to_string(),
		)
		.await
		.expect("registered");

	let Provider =
		State.GetDebugConfigurationProvider("node").expect("provider");

	assert_eq!(Provider.Body.ProviderHandle, 10);

	assert_eq!(Provider.Body.SideCarIdentifier, "sidecar-a");

	assert!(!Provider.Body.HasProvideMethod);

	assert!(!Provider.Body.HasResolveMethod);

	assert!(!Provider.Body.HasResolve2Method);

	let List = State.GetDebugConfigurationProviders("node");

	assert_eq!(List.len(), 1);

	assert_eq!(List[0].Body.ProviderHandle, 10);

	State
		.RegisterDebugConfigurationProvider(
			"node".to_string(),

			20,

			"sidecar-b".to_string(),
		)
		.await
		.expect("registered");

	let Provider =
		State.GetDebugConfigurationProvider("node").expect("provider");

	assert_eq!(Provider.Body.ProviderHandle, 20);

	assert_eq!(Provider.Body.SideCarIdentifier, "sidecar-b");

	let Handles:Vec<u32> = State
		.GetDebugConfigurationProviders("node")
		.iter()
		.map(|Provider| Provider.Body.ProviderHandle)
		.collect();

	assert_eq!(Handles, vec![10, 20]);

	// Re-registering an existing handle replaces its latest entry and moves
	// the handle to the end of the list.
	State
		.RegisterDebugConfigurationProvider(
			"node".to_string(),

			10,

			"sidecar-a2".to_string(),
		)
		.await
		.expect("registered");

	let Provider =
		State.GetDebugConfigurationProvider("node").expect("provider");

	assert_eq!(Provider.Body.ProviderHandle, 10);

	assert_eq!(Provider.Body.SideCarIdentifier, "sidecar-a2");

	let Handles:Vec<u32> = State
		.GetDebugConfigurationProviders("node")
		.iter()
		.map(|Provider| Provider.Body.ProviderHandle)
		.collect();

	assert_eq!(Handles, vec![20, 10]);

	assert_eq!(State.GetAllDebugConfigurationProviders().len(), 1);

	assert_eq!(
		State
			.GetAllDebugConfigurationProviders()
			.get("node")
			.map(|Provider| Provider.Body.ProviderHandle),

		Some(10)
	);

	// Capability flags update the latest entry and the matching list entry.
	assert!(
		State
			.SetDebugConfigurationProviderCapabilities(
				"missing", true, true, true,
			)
			.await
			.is_err()
	);

	State
		.SetDebugConfigurationProviderCapabilities("node", true, false, true)
		.await
		.expect("updated");

	let Provider =
		State.GetDebugConfigurationProvider("node").expect("provider");

	assert!(Provider.Body.HasProvideMethod);

	assert!(!Provider.Body.HasResolveMethod);

	assert!(Provider.Body.HasResolve2Method);

	let List = State.GetDebugConfigurationProviders("node");

	let Handle10 = List
		.iter()
		.find(|Provider| Provider.Body.ProviderHandle == 10)
		.expect("handle 10");

	assert!(Handle10.Body.HasProvideMethod);

	assert!(!Handle10.Body.HasResolveMethod);

	assert!(Handle10.Body.HasResolve2Method);

	let Handle20 = List
		.iter()
		.find(|Provider| Provider.Body.ProviderHandle == 20)
		.expect("handle 20");

	assert!(!Handle20.Body.HasProvideMethod);

	assert!(!Handle20.Body.HasResolveMethod);

	assert!(!Handle20.Body.HasResolve2Method);

	// Unregistering the latest handle removes the latest entry and drops the
	// matching list entry, keeping the other list entry.
	let Removed = State
		.UnregisterDebugConfigurationProviderByHandle(10)
		.await
		.expect("removed");

	assert_eq!(Removed.Body.ProviderHandle, 10);

	assert_eq!(Removed.Body.SideCarIdentifier, "sidecar-a2");

	assert!(Removed.Body.HasProvideMethod);

	assert!(!Removed.Body.HasResolveMethod);

	assert!(Removed.Body.HasResolve2Method);

	assert!(State.GetDebugConfigurationProvider("node").is_none());

	let Handles:Vec<u32> = State
		.GetDebugConfigurationProviders("node")
		.iter()
		.map(|Provider| Provider.Body.ProviderHandle)
		.collect();

	assert_eq!(Handles, vec![20]);

	// The remaining list-only handle is not found by the latest-map scan.
	assert!(
		State.UnregisterDebugConfigurationProviderByHandle(20).await.is_none()
	);

	let Handles:Vec<u32> = State
		.GetDebugConfigurationProviders("node")
		.iter()
		.map(|Provider| Provider.Body.ProviderHandle)
		.collect();

	assert_eq!(Handles, vec![20]);

	State
		.RegisterDebugConfigurationProvider(
			"chrome".to_string(),

			1,

			"sidecar-a".to_string(),
		)
		.await
		.expect("registered");

	State
		.RegisterDebugConfigurationProvider(
			"chrome".to_string(),

			2,

			"sidecar-b".to_string(),
		)
		.await
		.expect("registered");

	assert_eq!(
		State
			.UnregisterDebugConfigurationProviderByHandle(2)
			.await
			.expect("removed")
			.Body
			.ProviderHandle,

		2
	);

	assert!(State.GetDebugConfigurationProvider("chrome").is_none());

	let Handles:Vec<u32> = State
		.GetDebugConfigurationProviders("chrome")
		.iter()
		.map(|Provider| Provider.Body.ProviderHandle)
		.collect();

	assert_eq!(Handles, vec![1]);

	// Adapter descriptor factories: replace by type and remove by handle.
	State
		.RegisterDebugAdapterDescriptorFactory(
			"node".to_string(),

			30,

			"sidecar-a".to_string(),
		)
		.await
		.expect("factory");

	assert_eq!(
		State
			.GetDebugAdapterDescriptorFactory("node")
			.map(|Factory| (Factory.Body.FactoryHandle, Factory.Body.SideCarIdentifier)),

		Some((30, "sidecar-a".to_string()))
	);

	State
		.RegisterDebugAdapterDescriptorFactory(
			"node".to_string(),

			31,

			"sidecar-b".to_string(),
		)
		.await
		.expect("factory");

	assert_eq!(
		State
			.GetDebugAdapterDescriptorFactory("node")
			.map(|Factory| (Factory.Body.FactoryHandle, Factory.Body.SideCarIdentifier)),

		Some((31, "sidecar-b".to_string()))
	);

	State
		.RegisterDebugAdapterDescriptorFactory(
			"python".to_string(),

			30,

			"sidecar-c".to_string(),
		)
		.await
		.expect("factory");

	assert_eq!(State.GetAllDebugAdapterDescriptorFactories().len(), 2);

	let RemovedFactory = State
		.UnregisterDebugAdapterDescriptorFactoryByHandle(30)
		.await
		.expect("removed");

	assert_eq!(RemovedFactory.Body.FactoryHandle, 30);

	assert_eq!(RemovedFactory.Body.SideCarIdentifier, "sidecar-c");

	assert!(State.GetDebugAdapterDescriptorFactory("python").is_none());

	assert_eq!(
		State
			.GetDebugAdapterDescriptorFactory("node")
			.map(|Factory| Factory.Body.FactoryHandle),

		Some(31)
	);

	assert!(
		State
			.UnregisterDebugAdapterDescriptorFactoryByHandle(999)
			.await
			.is_none()
	);

	assert_eq!(
		State
			.UnregisterDebugAdapterDescriptorFactoryByHandle(31)
			.await
			.expect("removed")
			.Body
			.FactoryHandle,

		31
	);

	assert!(State.GetDebugAdapterDescriptorFactory("node").is_none());

	assert!(State.GetAllDebugAdapterDescriptorFactories().is_empty());

	// Provided/resolved configuration caches keep their exact shapes.
	let Provided = vec![
		json!({ "name": "Launch", "type": "node" }),

		json!({ "name": "Attach", "type": "node" }),
	];

	State.SetProvidedConfigurations("node", Provided.clone()).await;

	assert_eq!(State.GetProvidedConfigurations("node"), Some(Provided.clone()));

	assert_eq!(State.GetProvidedConfigurations("missing"), None);

	assert_eq!(
		State.Registry.Read(|Snapshot| {
			Snapshot.ProvidedConfigurations.get("node").cloned()
		}),

		Some(Value::Array(Provided.clone()))
	);

	State.SetProvidedConfigurations("node", Vec::new()).await;

	assert_eq!(State.GetProvidedConfigurations("node"), Some(Vec::new()));

	let Resolved = json!({
		"name": "Resolved",
		"request": "launch",
		"type": "node",
	});

	State.SetResolvedConfiguration("node", Resolved.clone()).await;

	assert_eq!(State.GetResolvedConfiguration("node"), Some(Resolved.clone()));

	assert_eq!(State.GetResolvedConfiguration("missing"), None);

	assert_eq!(
		State.Registry.Read(|Snapshot| {
			Snapshot.ResolvedConfigurations.get("node").cloned()
		}),

		Some(Resolved.clone())
	);

	let Replacement = json!({ "name": "Replacement", "type": "node" });

	State.SetResolvedConfiguration("node", Replacement.clone()).await;

	assert_eq!(State.GetResolvedConfiguration("node"), Some(Replacement));
}

use serde_json::{Value, json};

use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::DebugDebugStateRow as DebugState;
