//! # LibraryMountain::Environment::Interface::WindowProvider::Convert::TerminalToValue: converts a terminal record to the opaque terminal payload shape

/// Converts a terminal record to the opaque terminal payload shape.
pub(crate) fn Fn(
	Terminal:&crate::ApplicationState::DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO,
) -> Value {
	json!({
		"cwd": Terminal
			.CurrentWorkingDirectory
			.as_ref()
			.map(|Path| Path.to_string_lossy().to_string()),

		"id": Terminal.Identifier,

		"isPty": Terminal.IsPTY,

		"name": if Terminal.Title.is_empty() {
			Terminal.Name.clone()
		} else {
			Terminal.Title.clone()
		},

		"pid": Terminal.OSProcessIdentifier,

		"shellType": Terminal.ShellType,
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
