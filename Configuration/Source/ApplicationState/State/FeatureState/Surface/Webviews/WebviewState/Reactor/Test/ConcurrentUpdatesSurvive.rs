//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Reactor::Test::ConcurrentUpdatesSurvive: ConcurrentUpdatesSurvive

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(4)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// All writers race the very first write, so they race the lazy actor
		// start as well as each other's writes.
		let State = WebviewState::default();

		let mut Tasks = Vec::new();

		for Index in 0..32 {
			let State = State.clone();

			Tasks.push(tokio::spawn(async move {
				State
					.AddOrUpdate(
						format!("panel{Index}"),

						Panel(&format!("panel{Index}")),
					)
					.await;
			}));
		}

		for Task in Tasks {
			Task.await.expect("writer task");
		}

		assert_eq!(State.Count(), 32, "every concurrent add must survive");

		for Index in 0..32 {
			assert_eq!(
				State
					.Get(&format!("panel{Index}"))
					.expect("webview panel")
					.Handle,

				format!("panel{Index}")
			);
		}

		// Concurrent registrations to distinct ids all land.
		let mut Registrations = Vec::new();

		for Index in 0..32u32 {
			let State = State.clone();

			Registrations.push(tokio::spawn(async move {
				State
					.RegisterViewProvider(
						format!("view{Index}"),

						WebviewProviderRegistration {
							Handle:Index,
							Sidecar:"cocoon-main".to_string(),
							Options:None,
						},
					)
					.await;
			}));
		}

		for Task in Registrations {
			Task.await.expect("registration task");
		}

		assert_eq!(
			State.ViewProviderCount(),

			32,

			"every concurrent registration must survive"
		);

		// Concurrent runtime updates to one shared entry through cloned
		// handles must all land; the write gate and actor serialize them.
		State.AddOrUpdate("shared".to_string(), Panel("shared")).await;

		State.SetRuntime("shared".to_string(), RuntimeEntry("shared")).await;

		let mut Updates = Vec::new();

		for _ in 0..32 {
			let State = State.clone();

			Updates.push(tokio::spawn(async move {
				assert!(
					State
						.UpdateRuntime("shared", |Runtime| {
							Runtime.Performance.MessagesReceived = Runtime
								.Performance
								.MessagesReceived
								.saturating_add(1);
						})
						.await
				);
			}));
		}

		for Task in Updates {
			Task.await.expect("update task");
		}

		assert_eq!(State.Count(), 33);

		assert_eq!(
			State
				.GetRuntime("shared")
				.map(|Runtime| Runtime.Performance.MessagesReceived),

			Some(32),

			"every concurrent update must survive"
		);

		for Index in 0..32 {
			assert_eq!(
				State
					.Get(&format!("panel{Index}"))
					.expect("webview panel")
					.Handle,

				format!("panel{Index}")
			);
		}
	});
}

fn Panel(Handle:&str) -> WebviewStateDTO {

	WebviewStateDTO::New(
		Handle.to_string(),

		"land.webview".to_string(),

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

		"publisher.extension".to_string(),
	)
	.expect("webview DTO")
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
