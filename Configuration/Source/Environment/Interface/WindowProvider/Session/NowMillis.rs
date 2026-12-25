//! # LibraryMountain::Environment::Interface::WindowProvider::Session::NowMillis: fn

/// Current wall-clock time in milliseconds since the Unix epoch.
pub(crate) fn Fn() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}

use std::collections::BTreeMap;

use Common::{
	Configuration::{DTO::Overrides, Provider::Trait as _},
	Error::Common as Error_Common,
	IPC::SkyEvent,
	Window,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;

use super::super::super::super::MountainEnvironment::{
	MountainEnvironment,
	SubscriptionProvider,
};
