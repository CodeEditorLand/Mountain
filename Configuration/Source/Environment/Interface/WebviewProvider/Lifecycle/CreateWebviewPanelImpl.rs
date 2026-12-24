//! # LibraryMountain::Environment::Interface::WebviewProvider::Lifecycle::CreateWebviewPanelImpl: fn

use Common::{Error::Common as Error_Common, IPC::SkyEvent, Webview};
use serde_json::{Value, json};
use tauri::{Emitter, Manager, WebviewWindowBuilder};
use uuid::Uuid;
use super::super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::{ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO, dev_log};
use super::CreateWebviewPanelInner;

/// Lifecycle operations implementation for MountainEnvironment. Emits the
/// `webview.create` OTLP span around the inner body.
pub(in crate::Environment::Interface::WebviewProvider) async fn Fn(
	env:&MountainEnvironment,

	extension_data_value:Value,

	view_type:String,

	title:String,

	show_options_value:Value,

	panel_options_value:Value,

	content_options_value:Value,
) -> Result<String, Error_Common::Enum> {
	let Start = crate::IPC::DevLog::NowNano::Fn();

	let Outcome = CreateWebviewPanelInner::Fn(
		env,
		extension_data_value,
		view_type.clone(),
		title,
		show_options_value,
		panel_options_value,
		content_options_value,
	)
	.await;

	let Kind = match &Outcome {
		Ok(_) => "ok",

		Err(_) => "error",
	};

	crate::otel_span!(
		"webview.create",
		Start,
		&[("viewType", view_type.as_str()), ("outcome", Kind)]
	);

	Outcome
}
