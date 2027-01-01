//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Reactor::Test::SnapshotReadsReflectWrites: SnapshotReadsReflectWrites

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = WebviewState::default();

		let Handle = &State.Webviews;

		// First async write lazily starts the actor; the snapshot reads below
		// observe the published tables.
		State.AddOrUpdate("panel".to_string(), Panel("panel")).await;

		assert_eq!(State.Count(), 1);

		assert_eq!(
			State.Get("panel").map(|Webview| Webview.Title),

			Some("Panel panel".to_string())
		);

		assert_eq!(State.GetHTML("panel"), Some(String::new()));

		let BeforeMutation = Handle.Snapshot();

		assert!(State.MarkReady("panel").await);

		assert!(State.SetHTML("panel", "<h1>hi</h1>".to_string()).await);

		assert_eq!(State.Get("panel").map(|Webview| Webview.Ready), Some(true));

		assert_eq!(State.GetHTML("panel"), Some("<h1>hi</h1>".to_string()));

		// An already-taken snapshot stays immutable.
		assert_eq!(
			BeforeMutation
				.ActiveWebviews
				.get("panel")
				.map(|Webview| Webview.Ready),

			Some(false)
		);

		assert_eq!(
			BeforeMutation
				.ActiveWebviews
				.get("panel")
				.map(|Webview| Webview.HTML.clone()),

			Some(String::new())
		);

		State.SetTitle("panel", "Renamed".to_string()).await;

		assert_eq!(
			State.Get("panel").map(|Webview| Webview.Title),

			Some("Renamed".to_string())
		);

		State.SetVisible("panel", true).await;

		assert_eq!(
			State.Get("panel").map(|Webview| Webview.IsVisible),

			Some(true)
		);

		// AddOrUpdate replaces the whole panel row.
		State.AddOrUpdate("panel".to_string(), Panel("panel")).await;

		assert_eq!(
			State.Get("panel").map(|Webview| Webview.Title),

			Some("Panel panel".to_string())
		);

		assert_eq!(
			State.Get("panel").map(|Webview| Webview.Ready),

			Some(false)
		);

		assert_eq!(State.GetHTML("panel"), Some(String::new()));

		// Removing drops the panel from the latest snapshot.
		State.Remove("panel").await;

		assert_eq!(State.Count(), 0);

		assert!(!State.Contains("panel"));

		assert!(State.Get("panel").is_none());

		assert!(State.GetAll().is_empty());

		// Clearing drops every active panel but leaves registrations and
		// runtime entries untouched.
		State.AddOrUpdate("alpha".to_string(), Panel("alpha")).await;

		State.AddOrUpdate("beta".to_string(), Panel("beta")).await;

		State
			.RegisterViewProvider("view.alpha".to_string(), Registration(1))
			.await;

		State
			.RegisterSerializer("type.alpha".to_string(), Registration(2))
			.await;

		State.SetRuntime("alpha".to_string(), RuntimeEntry("alpha")).await;

		assert_eq!(State.Count(), 2);

		State.Clear().await;

		assert_eq!(State.Count(), 0);

		assert!(State.GetAll().is_empty());

		assert!(!State.Contains("alpha"));

		assert!(!State.Contains("beta"));

		assert_eq!(State.ViewProviderCount(), 1);

		assert_eq!(State.SerializerCount(), 1);

		assert!(State.GetRuntime("alpha").is_some());
	});
}

fn Panel(Handle:&str) -> WebviewStateDTO {

	WebviewStateDTO::New(
		Handle.to_string(),

		"land.webview".to_string(),

		format!("Panel {Handle}"),

		ContentOptions(),

		serde_json::json!({}),

		"cocoon-main".to_string(),

		"publisher.extension".to_string(),
	)
	.expect("webview DTO")
}

fn ContentOptions() -> Common::Webview::DTO::WebviewDTORow {

	Common::Webview::DTO::WebviewDTORow {
		EnableCommandURIs:None,

		EnableScripts:None,

		EnableForms:None,

		PortMapping:None,

		LocalResourceRoots:None,
	}
}

fn Registration(Handle:u32) -> WebviewProviderRegistration {

	WebviewProviderRegistration {
		Handle,

		Sidecar:"cocoon-main".to_string(),

		Options:None,
	}
}

fn RuntimeEntry(Handle:&str) -> WebviewRuntime {

	WebviewRuntime { Handle:Handle.to_string(), ..Default::default() }
}

use crate::ApplicationState::{
	DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO as WebviewStateDTO,
	State::FeatureState::Surface::Webviews::{
		WebviewProviderRegistration::WebviewsWebviewProviderRegistration as WebviewProviderRegistration,
		WebviewRuntime::WebviewsWebviewRuntime as WebviewRuntime,
		WebviewState::WebviewsWebviewState as WebviewState,
	},
};
