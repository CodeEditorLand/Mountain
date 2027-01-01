//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Reactor::Test::ActiveWebviewParity: ActiveWebviewParity

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = WebviewState::default();

		for Handle in ["alpha", "beta", "gamma"] {
			State.AddOrUpdate(Handle.to_string(), Panel(Handle)).await;
		}

		assert_eq!(State.Count(), 3);

		assert!(State.Contains("alpha"));

		assert!(State.Contains("beta"));

		assert!(State.Contains("gamma"));

		assert!(!State.Contains("missing"));

		assert_eq!(
			State.Get("beta").map(|Webview| Webview.Title),

			Some("Panel beta".to_string())
		);

		assert!(State.Get("missing").is_none());

		let All = State.GetAll();

		assert_eq!(All.len(), 3);

		for Handle in ["alpha", "beta", "gamma"] {
			assert_eq!(
				All.get(Handle).map(|Webview| Webview.Title.clone()),

				Some(format!("Panel {Handle}"))
			);
		}

		// `GetAll` hands out detached clones: mutating one must not touch
		// state.
		let mut Detached = State.GetAll();

		if let Some(Webview) = Detached.get_mut("alpha") {
			Webview.Title = "mutated".to_string();
		}

		assert_eq!(
			State.Get("alpha").map(|Webview| Webview.Title),

			Some("Panel alpha".to_string())
		);

		// Existing-panel updates apply; absent ids are no-ops.
		assert!(State.MarkReady("beta").await);

		assert!(!State.MarkReady("missing").await);

		assert!(State.SetHTML("beta", "<p>beta</p>".to_string()).await);

		assert!(!State.SetHTML("missing", "<p>missing</p>".to_string()).await);

		State.SetTitle("beta", "Beta Renamed".to_string()).await;

		State.SetVisible("beta", true).await;

		assert_eq!(
			State.Get("beta").map(|Webview| Webview.Title),

			Some("Beta Renamed".to_string())
		);

		assert_eq!(State.GetHTML("beta"), Some("<p>beta</p>".to_string()));

		assert_eq!(
			State.Get("beta").map(|Webview| (Webview.Ready, Webview.IsVisible)),

			Some((true, true))
		);

		State.SetTitle("missing", "Created?".to_string()).await;

		State.SetVisible("missing", true).await;

		assert!(!State.Contains("missing"));

		assert_eq!(State.Count(), 3);

		// Removing an absent id is a no-op; removing an existing one drops it.
		State.Remove("missing").await;

		assert_eq!(State.Count(), 3);

		State.Remove("beta").await;

		assert_eq!(State.Count(), 2);

		assert!(!State.Contains("beta"));

		assert_eq!(State.GetAll().len(), 2);

		assert!(State.Get("beta").is_none());

		// Clones share the latest snapshot, the actor and the write gate.
		let Clone = State.clone();

		State.AddOrUpdate("delta".to_string(), Panel("delta")).await;

		assert_eq!(Clone.Count(), 3);

		assert_eq!(
			Clone.Get("delta").map(|Webview| Webview.Title),

			Some("Panel delta".to_string())
		);

		Clone.SetTitle("delta", "Delta Renamed".to_string()).await;

		assert_eq!(
			State.Get("delta").map(|Webview| Webview.Title),

			Some("Delta Renamed".to_string())
		);

		Clone.Remove("gamma").await;

		assert!(!State.Contains("gamma"));

		assert_eq!(State.Count(), 2);

		State.Clear().await;

		assert_eq!(State.Count(), 0);

		assert!(State.GetAll().is_empty());

		assert!(!Clone.Contains("alpha"));

		assert!(!Clone.Contains("delta"));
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

use crate::ApplicationState::{
	DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO as WebviewStateDTO,
	State::FeatureState::Surface::Webviews::WebviewState::WebviewsWebviewState as WebviewState,
};
