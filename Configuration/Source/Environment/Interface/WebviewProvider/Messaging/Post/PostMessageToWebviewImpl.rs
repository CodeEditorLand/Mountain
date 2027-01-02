//! # LibraryMountain::Environment::Interface::WebviewProvider::Messaging::Post::PostMessageToWebviewImpl: messaging operations implementation for MountainEnvironment

/// Messaging operations implementation for MountainEnvironment. Emits the
/// `webview.postMessage` OTLP span.
pub(crate) async fn Fn(
	env: &MountainEnvironment,

	handle: String,

	message: Value,
) -> Result<bool, Error_Common::ErrorCommon> {
	let Start = crate::IPC::DevLog::NowNano::Fn();

	let Outcome = PostMessageToWebviewInner(env, handle.clone(), message).await;

	let Kind = match &Outcome {
		Ok(true) => "sent",

		Ok(false) => "missing",

		Err(_) => "error",
	};

	crate::otel_span!(
		Common::Generated::TelemetrySchema::Event::WebviewPostMessage.ID(),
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

use Common::{Error::Common as Error_Common, IPC::SkyEvent};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{Emitter, Listener, Manager};

use super::{
	super::super::super::super::super::MountainEnvironment::MountainEnvironment,
	PostMessageToWebviewInner::Fn as PostMessageToWebviewInner,
};
use crate::dev_log;
