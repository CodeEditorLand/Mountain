//! # LibraryMountain::Environment::Interface::WebviewProvider::Lifecycle::RevealWebviewPanelImpl: reveals (shows and focuses) a Webview panel

/// Reveals (shows and focuses) a Webview panel. Emits the `webview.reveal`
/// OTLP span.
pub(crate) async fn Fn(
	env: &MountainEnvironment,

	handle: String,

	show_options_value: Value,
) -> Result<(), Error_Common::ErrorCommon> {
	let Start = crate::IPC::DevLog::NowNano::Fn();

	let Outcome =
		RevealWebviewPanelInner::Fn(env, handle.clone(), show_options_value)
			.await;

	let Kind = match &Outcome {
		Ok(_) => "ok",

		Err(_) => "error",
	};

	crate::otel_span!(
		Common::Generated::TelemetrySchema::Event::WebviewReveal.ID(),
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
	RevealWebviewPanelInner,
};
use crate::{
	ApplicationState::DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO as WebviewStateDTO,
	dev_log,
};
