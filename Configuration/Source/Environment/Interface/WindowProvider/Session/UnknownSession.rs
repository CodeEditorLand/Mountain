//! # LibraryMountain::Environment::Interface::WindowProvider::Session::UnknownSession: fn

/// Builds the `InvalidArgument` error for an unknown session handle.
pub(crate) fn Fn(Kind:&str, SessionID:u32) -> Error_Common::Enum {

	Error_Common::Enum::InvalidArgument {
		ArgumentName:"SessionID".to_string(),

		Reason:format!("Unknown {} session {}", Kind, SessionID),
	}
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
