//! # LibraryMountain::Environment::Interface::WebviewProvider::Messaging::Post::PostMessageToWebviewImpl: leaf

use std::collections::HashMap;
use Common::{Error::Common as Error_Common, IPC::SkyEvent};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{Emitter, Listener, Manager};
use uuid::Uuid;
use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;

use super::PostMessageToWebviewInner::Fn as PostMessageToWebviewInner;
/// Messaging operations implementation for MountainEnvironment. Emits the
/// `webview.postMessage` OTLP span.
pub(in crate::Environment::Interface::WebviewProvider) async fn Fn(
	env:&MountainEnvironment,

	handle:String,

	message:Value,
) -> Result<bool, Error_Common::Enum> {
	let Start = crate::IPC::DevLog::NowNano::Fn();

	let Outcome = PostMessageToWebviewInner(env, handle.clone(), message).await;

	let Kind = match &Outcome {
		Ok(true) => "sent",

		Ok(false) => "missing",

		Err(_) => "error",
	};

	crate::otel_span!(
		"webview.postMessage",
		Start,
		&[("handle", handle.as_str()), ("outcome", Kind)]
	);

	Outcome
}
