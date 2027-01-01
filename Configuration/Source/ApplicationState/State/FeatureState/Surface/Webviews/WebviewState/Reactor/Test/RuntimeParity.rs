//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Reactor::Test::RuntimeParity: RuntimeParity

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = WebviewState::default();

		// Set, read, update and remove a runtime entry.
		State.SetRuntime("h1".to_string(), RuntimeEntry("h1")).await;

		assert_eq!(
			State.GetRuntime("h1").map(|Runtime| Runtime.Handle),

			Some("h1".to_string())
		);

		assert!(State.GetRuntime("missing").is_none());

		assert!(
			State
				.UpdateRuntime("h1", |Runtime| {
					Runtime.Paused = true;

					Runtime.Performance.MessagesReceived =
						Runtime.Performance.MessagesReceived.saturating_add(1);

					Runtime.Performance.LastActivityAtMs = 123;
				})
				.await
		);

		let Updated = State.GetRuntime("h1").expect("runtime");

		assert!(Updated.Paused);

		assert_eq!(Updated.Performance.MessagesReceived, 1);

		assert_eq!(Updated.Performance.LastActivityAtMs, 123);

		// Updating an absent entry is a no-op.
		let Ran =
			std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));

		let RanInUpdate = std::sync::Arc::clone(&Ran);

		assert!(
			!State
				.UpdateRuntime("missing", move |Runtime| {
					RanInUpdate
						.store(true, std::sync::atomic::Ordering::SeqCst);

					Runtime.Paused = true;
				})
				.await
		);

		assert!(!Ran.load(std::sync::atomic::Ordering::SeqCst));

		assert!(State.GetRuntime("missing").is_none());

		let Removed = State.RemoveRuntime("h1").await.expect("removed runtime");

		assert_eq!(Removed.Handle, "h1");

		assert!(Removed.Paused);

		assert!(State.GetRuntime("h1").is_none());

		assert!(State.RemoveRuntime("h1").await.is_none());

		// MigrateRuntime moves the entry, rewrites Handle and keeps fields.
		State.SetRuntime("old".to_string(), RuntimeEntry("old")).await;

		assert!(
			State
				.UpdateRuntime("old", |Runtime| {
					Runtime.Cluster = Some("alpha".to_string());

					Runtime.Performance.MessagesPosted = 5;
				})
				.await
		);

		assert!(State.MigrateRuntime("old", "new").await);

		assert!(State.GetRuntime("old").is_none());

		let Migrated = State.GetRuntime("new").expect("migrated runtime");

		assert_eq!(Migrated.Handle, "new");

		assert_eq!(Migrated.Cluster, Some("alpha".to_string()));

		assert_eq!(Migrated.Performance.MessagesPosted, 5);

		// A second migration from the now-empty source reports false.
		assert!(!State.MigrateRuntime("old", "new").await);

		// Same-handle migration keeps the entry with its rewritten handle.
		State.SetRuntime("same".to_string(), RuntimeEntry("same")).await;

		assert!(State.MigrateRuntime("same", "same").await);

		assert_eq!(
			State.GetRuntime("same").map(|Runtime| Runtime.Handle),

			Some("same".to_string())
		);

		// Migrating onto an existing destination replaces its entry.
		State.SetRuntime("src".to_string(), RuntimeEntry("src")).await;

		State.SetRuntime("dst".to_string(), RuntimeEntry("dst")).await;

		assert!(
			State
				.UpdateRuntime("src", |Runtime| {
					Runtime.Offline = true;
				})
				.await
		);

		assert!(State.MigrateRuntime("src", "dst").await);

		assert!(State.GetRuntime("src").is_none());

		let Replaced = State.GetRuntime("dst").expect("destination runtime");

		assert_eq!(Replaced.Handle, "dst");

		assert!(Replaced.Offline);

		// GetClusters groups by explicit cluster or
		// ExtensionIdentifier::ViewType and keeps ascending handle order inside
		// each cluster.
		State
			.AddOrUpdate("p1".to_string(), PanelWith("p1", "type.a", "ext.one"))
			.await;

		State
			.AddOrUpdate("p2".to_string(), PanelWith("p2", "type.a", "ext.one"))
			.await;

		State
			.AddOrUpdate("p3".to_string(), PanelWith("p3", "type.b", "ext.two"))
			.await;

		State
			.AddOrUpdate("p4".to_string(), PanelWith("p4", "type.b", "ext.two"))
			.await;

		State
			.AddOrUpdate("p5".to_string(), PanelWith("p5", "type.b", "ext.two"))
			.await;

		State.SetRuntime("p3".to_string(), RuntimeEntry("p3")).await;

		assert!(
			State
				.UpdateRuntime("p3", |Runtime| {
					Runtime.Cluster = Some("explicit".to_string());
				})
				.await
		);

		State.SetRuntime("p4".to_string(), RuntimeEntry("p4")).await;

		assert!(
			State
				.UpdateRuntime("p4", |Runtime| {
					Runtime.Cluster = None;
				})
				.await
		);

		let Clusters = State.GetClusters();

		assert_eq!(Clusters.len(), 3);

		assert_eq!(
			Clusters.get("ext.one::type.a"),

			Some(&vec!["p1".to_string(), "p2".to_string()])
		);

		assert_eq!(Clusters.get("explicit"), Some(&vec!["p3".to_string()]));

		assert_eq!(
			Clusters.get("ext.two::type.b"),

			Some(&vec!["p4".to_string(), "p5".to_string()])
		);

		// Clearing active panels does not prune runtime entries.
		State.Clear().await;

		assert!(State.GetClusters().is_empty());

		assert!(State.GetRuntime("p3").is_some());
	});
}

fn PanelWith(
	Handle:&str,

	ViewType:&str,

	ExtensionIdentifier:&str,
) -> WebviewStateDTO {

	WebviewStateDTO::New(
		Handle.to_string(),

		ViewType.to_string(),

		format!("Panel {Handle}"),

		Common::Webview::DTO::WebviewDTORow {
			EnableCommandURIs:None,
			EnableScripts:None,
			EnableForms:None,
			PortMapping:None,
			LocalResourceRoots:None,
		},

		serde_json::json!({}),

		"cocoon-main".to_string(),

		ExtensionIdentifier.to_string(),
	)
	.expect("webview DTO")
}

fn RuntimeEntry(Handle:&str) -> WebviewRuntime {

	WebviewRuntime { Handle:Handle.to_string(), ..Default::default() }
}

use crate::ApplicationState::{
	DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO as WebviewStateDTO,
	State::FeatureState::Surface::Webviews::{
		WebviewRuntime::WebviewsWebviewRuntime as WebviewRuntime,
		WebviewState::WebviewsWebviewState as WebviewState,
	},
};
