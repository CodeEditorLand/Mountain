//! # LibraryMountain::Environment::Interface::WebviewProvider::Configuration::SetWebviewOptionsImpl: fn

/// Configuration operations implementation for MountainEnvironment. Emits the
/// `webview.setOptions` OTLP span.
pub(crate) async fn Fn(
	env:&MountainEnvironment,

	handle:String,

	options_value:Value,
) -> Result<(), Error_Common::Enum> {

	let Start = crate::IPC::DevLog::NowNano::Fn();

	let Outcome =
		SetWebviewOptionsInner::Fn(env, handle.clone(), options_value).await;

	let Kind = match &Outcome {
		Ok(_) => "ok",

		Err(_) => "error",
	};

	crate::otel_span!(
		"webview.setOptions",

		Start,

		&[("handle", handle.as_str()), ("outcome", Kind)]
	);

	Outcome
}

use std::{collections::HashMap, sync::Arc};

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{Provider::Trait as _, SkyEvent},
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
