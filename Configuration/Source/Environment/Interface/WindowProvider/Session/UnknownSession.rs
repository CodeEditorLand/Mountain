//! # LibraryMountain::Environment::Interface::WindowProvider::Session::UnknownSession: builds the `InvalidArgument` error for an unknown session handle

/// Builds the `InvalidArgument` error for an unknown session handle.
pub(crate) fn Fn(Kind: &str, SessionID: u32) -> Error_Common::ErrorCommon {
	Error_Common::ErrorCommon::InvalidArgument {
		ArgumentName: "SessionID".to_string(),

		Reason: format!("Unknown {} session {}", Kind, SessionID),
	}
}

use Common::{
	Configuration::{DTO::Overrides, Provider::ConfigurationProvider as _},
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
