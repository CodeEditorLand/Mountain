//! # LibraryMountain::Environment::Interface::WebviewProvider::Configuration::SetWebviewOptionsImpl: configuration operations implementation for MountainEnvironment

/// Configuration operations implementation for MountainEnvironment. Emits the
/// `webview.setOptions` OTLP span.
pub(crate) async fn Fn(
	env: &MountainEnvironment,

	handle: String,

	options_value: Value,
) -> Result<(), Error_Common::ErrorCommon> {
	let Start = crate::IPC::DevLog::NowNano::Fn();

	let Outcome =
		SetWebviewOptionsInner::Fn(env, handle.clone(), options_value).await;

	let Kind = match &Outcome {
		Ok(_) => "ok",

		Err(_) => "error",
	};

	crate::otel_span!(
		Common::Generated::TelemetrySchema::Event::WebviewSetOptions.ID(),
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
	SetWebviewOptionsInner,
};
use crate::dev_log;
