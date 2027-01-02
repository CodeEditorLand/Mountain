//! # LibraryMountain::Environment::Interface::WindowProvider::Session::ParseURI: parses `Text` as a URI, falling back to a filesystem path

/// Parses `Text` as a URI, falling back to a filesystem path.
pub(crate) fn Fn(Text: &str) -> Result<Url, Error_Common::ErrorCommon> {
	if let Ok(Parsed) = Url::parse(Text) {
		return Ok(Parsed);
	}

	if let Ok(Parsed) = Url::from_file_path(Text) {
		return Ok(Parsed);
	}

	Err(Error_Common::ErrorCommon::InvalidArgument {
		ArgumentName: "URI".to_string(),
		Reason: format!("Cannot parse URI '{}'", Text),
	})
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
