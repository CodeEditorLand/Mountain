//! # LibraryMountain::Environment::Interface::WebviewProvider::Lifecycle::DisposeWebviewPanelImpl: disposes a Webview panel and cleans up all associated resources

/// Disposes a Webview panel and cleans up all associated resources. Emits the
/// `webview.dispose` OTLP span.
pub(crate) async fn Fn(
	env: &MountainEnvironment,

	handle: String,
) -> Result<(), Error_Common::ErrorCommon> {
	let Start = crate::IPC::DevLog::NowNano::Fn();

	let Outcome = DisposeWebviewPanelInner::Fn(env, handle.clone()).await;

	let Kind = match &Outcome {
		Ok(_) => "ok",

		Err(_) => "error",
	};

	crate::otel_span!(
		Common::Generated::TelemetrySchema::Event::WebviewDispose.ID(),
		Start,
		&[
			(
				Common::Generated::TelemetrySchema::OTelAttributes::Handle,
				handle.as_str()
			),
			(Common::Generated::TelemetrySchema::OTelAttributes::Outcome, Kind)
		]
	);

	Outcome
}

use Common::{Error::Common as Error_Common, IPC::SkyEvent, Webview};
use serde_json::{Value, json};
use tauri::{Emitter, Manager, WebviewWindowBuilder};

use super::{
	super::super::super::super::{
		MountainEnvironment::MountainEnvironment,
		Utility,
	},
	DisposeWebviewPanelInner,
};
use crate::{
	ApplicationState::DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO as WebviewStateDTO,
	dev_log,
};
