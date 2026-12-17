//! # Mountain::Command::LanguageFeature::MountainProvideCodeActions
//!
//! ## What this is
//!
//! Tauri command `MountainProvideCodeActions`: quick fixes and refactorings
//! for a code range, delegating to
//! `LanguageFeature::CodeActions::provide_code_actions_impl`.
//!
//! ## What it refuses
//!
//! - Nothing locally: errors from the implementation propagate as strings.

use serde_json::Value;
use tauri::{AppHandle, Wry, command};

use crate::{Command::LanguageFeature::CodeActions, dev_log};

#[command]
/// Mountains provide code actions.
pub async fn MountainProvideCodeActions(
	application_handle:AppHandle<Wry>,

	uri:String,

	position:Value,

	context:Value,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"[Language Feature] Providing code actions for: {} at {:?}",
		uri,
		position
	);

	CodeActions::provide_code_actions_impl(
		application_handle,
		uri,
		position,
		context,
	)
	.await
}
