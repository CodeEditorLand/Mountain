//! # Mountain::Command::LanguageFeature::MountainProvideDefinition
//!
//! ## What this is
//!
//! Tauri command `MountainProvideDefinition` (go-to-definition): delegates to
//! `LanguageFeature::Definition::provide_definition_impl` with the URI and
//! position.
//!
//! ## What it refuses
//!
//! - Nothing locally: errors from the implementation propagate.

use serde_json::Value;
use tauri::{AppHandle, Wry, command};

use crate::{Command::LanguageFeature::Definition, dev_log};

#[command]
/// Mountains provide definition.
pub async fn MountainProvideDefinition(
	application_handle:AppHandle<Wry>,

	uri:String,

	position:Value,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"[Language Feature] Providing definition for: {} at {:?}",
		uri,
		position
	);

	Definition::provide_definition_impl(application_handle, uri, position).await
}
