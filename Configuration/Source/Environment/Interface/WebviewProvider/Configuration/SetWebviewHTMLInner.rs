//! # LibraryMountain::Environment::Interface::WebviewProvider::Configuration::SetWebviewHTMLInner: stores the HTML and emits it on the target webview window

/// Stores the HTML and emits it on the target webview window.
pub(crate) async fn Fn(
	env: &MountainEnvironment,

	handle: String,

	html: String,
) -> Result<(), Error_Common::ErrorCommon> {
	dev_log!(
		"extensions",
		"[WebviewProvider] Setting HTML for Webview: {} ({} bytes)",
		handle,
		html.len()
	);

	// Capture the HTML on the webview state so reveal can re-serve it.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	env.ApplicationState.Feature.Webviews.SetHTML(&handle, html.clone());

	#[cfg(feature = "ReactorSurfaceState")]
	env.ApplicationState.Feature.Webviews.SetHTML(&handle, html.clone()).await;

	let HTMLBytes = html.len() as u64;

	let Now = Hosted::Time::Now_Millis::Fn();

	#[cfg(not(feature = "ReactorSurfaceState"))]
	let _ =
		env.ApplicationState.Feature.Webviews.UpdateRuntime(&handle, |State| {
			State.Performance.HTMLBytes = HTMLBytes;

			State.Performance.LastActivityAtMs = Now;
		});

	#[cfg(feature = "ReactorSurfaceState")]
	let _ = env
		.ApplicationState
		.Feature
		.Webviews
		.UpdateRuntime(&handle, move |State| {
			State.Performance.HTMLBytes = HTMLBytes;

			State.Performance.LastActivityAtMs = Now;
		})
		.await;

	// Refresh the cross-panel content cache keyed by (extension, view type)
	// so a reopened panel of the same kind paints its last content.
	if let Some(Webview) = env.ApplicationState.Feature.Webviews.Get(&handle) {
		super::super::Cache::Put(
			&Webview.ExtensionIdentifier,
			&Webview.ViewType,
			&html,
		);
	}

	// Webview CSP is decided by the single authorization evaluator: a missing
	// policy prompts (the extension is notified through `onMissingCsp`, as
	// before), and the prompt is audited.
	let Policy = Hosted::Authorization::Policy {
		WebviewContentSecurityPolicy:
			Hosted::Authorization::ContentSecurityPolicy::Detect(&html),

		..Default::default()
	};

	let Outcome = Hosted::Authorization::Evaluate(
		&[Hosted::Authorization::Requirement::WebviewContentSecurityPolicy],
		&Policy,
	);

	if !Outcome.Decision.Is_Allowed() {
		// swallow-policy: justified: Audit.Record returns the diagnostic
		// record; not a failure
		let _ = Outcome.Audit.Record();

		if let Some(Webview) =
			env.ApplicationState.Feature.Webviews.Get(&handle)
		{
			if let Err(Error) = {
				let Eliminated: Arc<dyn IPC::Provider::IPCProviderTrait> =
					env.Require();

				Eliminated
			}
			.SendNotificationToSideCar(
				"cocoon-main".to_string(),
				"ExtHostWebviews$onMissingCsp".to_string(),
				json!([handle.clone(), Webview.ExtensionIdentifier]),
			)
			.await
			{
				crate::dev_log!(
					"ipc",
					"warn: [SkyEmit] Cocoon notification failed: {:?}",
					Error
				);
			}
		}
	}

	match env.ApplicationHandle.get_webview_window(&handle) {
		Some(webview_window) => {
			webview_window
				.emit::<Value>(
					SkyEvent::Enum::WebviewSetHTML.AsStr(),
					json!({ "handle": handle, "html": html }),
				)
				.map_err(|error| {
					Error_Common::ErrorCommon::IPCError {
						Description: format!(
							"Failed to set Webview HTML: {}",
							error
						),
					}
				})?;

			Ok(())
		},

		None => {
			Err(Error_Common::ErrorCommon::WebviewNotFound { Handle: handle })
		},
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{Provider::IPCProviderTrait as _, SkyEvent},
};
use serde_json::{Value, json};
use tauri::{Emitter, Manager};

use super::super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
use crate::dev_log;
