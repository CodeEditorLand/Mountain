//! # LibraryMountain::Environment::Interface::WebviewProvider::Lifecycle::RevealWebviewPanelImpl: fn

use Common::{Error::Common as Error_Common, IPC::SkyEvent, Webview};
use serde_json::{Value, json};
use tauri::{Emitter, Manager, WebviewWindowBuilder};
use uuid::Uuid;
use super::super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::{ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO, dev_log};
use super::RevealWebviewPanelInner;

/// Reveals (shows and focuses) a Webview panel. Emits the `webview.reveal`
/// OTLP span.
pub(in crate::Environment::Interface::WebviewProvider) async fn Fn(
	env:&MountainEnvironment,

	handle:String,

	show_options_value:Value,
) -> Result<(), Error_Common::Enum> {
	let Start = crate::IPC::DevLog::NowNano::Fn();

	let Outcome =
		RevealWebviewPanelInner::Fn(env, handle.clone(), show_options_value).await;

	let Kind = match &Outcome {
		Ok(_) => "ok",

		Err(_) => "error",
	};

	crate::otel_span!(
		"webview.reveal",
		Start,
		&[("handle", handle.as_str()), ("outcome", Kind)]
	);

	Outcome
}
