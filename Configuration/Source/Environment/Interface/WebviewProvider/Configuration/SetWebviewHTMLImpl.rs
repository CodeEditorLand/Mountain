//! # LibraryMountain::Environment::Interface::WebviewProvider::Configuration::SetWebviewHTMLImpl: sets the HTML content of a Webview

/// Sets the HTML content of a Webview. Emits the `webview.setHtml` OTLP span.
pub(crate) async fn Fn(
	env: &MountainEnvironment,

	handle: String,

	html: String,
) -> Result<(), Error_Common::ErrorCommon> {
	let Start = crate::IPC::DevLog::NowNano::Fn();

	let Outcome = SetWebviewHTMLInner::Fn(env, handle.clone(), html).await;

	let Kind = match &Outcome {
		Ok(_) => "ok",

		Err(_) => "error",
	};

	crate::otel_span!(
		Common::Generated::TelemetrySchema::Event::WebviewSetHTML.ID(),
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

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{Provider::IPCProviderTrait as _, SkyEvent},
};
use serde_json::{Value, json};
use tauri::{Emitter, Manager};

use super::{
	super::super::super::super::{
		MountainEnvironment::MountainEnvironment,
		Utility,
	},
	SetWebviewHTMLInner,
};
use crate::dev_log;
