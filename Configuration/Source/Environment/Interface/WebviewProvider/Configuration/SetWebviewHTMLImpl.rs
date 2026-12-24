//! # LibraryMountain::Environment::Interface::WebviewProvider::Configuration::SetWebviewHTMLImpl: fn

use std::{collections::HashMap, sync::Arc};
use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{Provider::Trait as _, SkyEvent},
};
use serde_json::{Value, json};
use tauri::{Emitter, Manager};
use super::super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;
use super::SetWebviewHTMLInner;

/// Sets the HTML content of a Webview. Emits the `webview.setHtml` OTLP span.
pub(in crate::Environment::Interface::WebviewProvider) async fn Fn(
	env:&MountainEnvironment,

	handle:String,

	html:String,
) -> Result<(), Error_Common::Enum> {
	let Start = crate::IPC::DevLog::NowNano::Fn();

	let Outcome = SetWebviewHTMLInner::Fn(env, handle.clone(), html).await;

	let Kind = match &Outcome {
		Ok(_) => "ok",

		Err(_) => "error",
	};

	crate::otel_span!(
		"webview.setHtml",
		Start,
		&[("handle", handle.as_str()), ("outcome", Kind)]
	);

	Outcome
}
