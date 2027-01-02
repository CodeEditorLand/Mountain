//! # LibraryMountain::Environment::Interface::WindowProvider::Session::MergeSessionOptions: merges option fields into a session snapshot, mirroring camelCase aliases

/// Merges option fields into a session snapshot, mirroring camelCase aliases.
pub(crate) fn Fn(
	Target: &mut serde_json::Map<String, Value>,

	Source: &serde_json::Map<String, Value>,
) {
	for (Name, Value_) in Source {
		if Name == "id" || Name == "sessionId" {
			continue;
		}

		Target.insert(Name.clone(), Value_.clone());

		if Name == "placeholder" {
			Target.insert("placeHolder".to_string(), Value_.clone());
		}

		if Name == "placeHolder" {
			Target.insert("placeholder".to_string(), Value_.clone());
		}

		if Name == "canPickMany" {
			Target.insert("canSelectMany".to_string(), Value_.clone());
		}

		if Name == "canSelectMany" {
			Target.insert("canPickMany".to_string(), Value_.clone());
		}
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
