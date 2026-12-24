//! # LibraryMountain::Environment::Interface::WebviewProvider::Lifecycle::DisposeWebviewPanelImpl: fn

use Common::{Error::Common as Error_Common, IPC::SkyEvent, Webview};
use serde_json::{Value, json};
use tauri::{Emitter, Manager, WebviewWindowBuilder};
use uuid::Uuid;
use super::super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::{ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO, dev_log};
use super::DisposeWebviewPanelInner;

/// Disposes a Webview panel and cleans up all associated resources. Emits the
/// `webview.dispose` OTLP span.
pub(in crate::Environment::Interface::WebviewProvider) async fn Fn(
	env:&MountainEnvironment,

	handle:String,
) -> Result<(), Error_Common::Enum> {
	let Start = crate::IPC::DevLog::NowNano::Fn();

	let Outcome = DisposeWebviewPanelInner::Fn(env, handle.clone()).await;

	let Kind = match &Outcome {
		Ok(_) => "ok",

		Err(_) => "error",
	};

	crate::otel_span!(
		"webview.dispose",
		Start,
		&[("handle", handle.as_str()), ("outcome", Kind)]
	);

	Outcome
}
