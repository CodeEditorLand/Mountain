//! # Mountain::Command::LanguageFeature::MountainProvideCompletions
//!
//! ## What this is
//!
//! Tauri command `MountainProvideCompletions`: code-completion suggestions,
//! delegating to `LanguageFeature::Completions::provide_completions_impl`.
//!
//! ## What it refuses
//!
//! - Nothing locally: errors from the implementation propagate as strings.

use serde_json::Value;
use tauri::{AppHandle, Wry, command};

use crate::{Command::LanguageFeature::Completions, dev_log};

#[command]
/// Mountains provide completions.
pub async fn MountainProvideCompletions(
	application_handle:AppHandle<Wry>,

	uri:String,

	position:Value,

	context:Value,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"[Language Feature] Providing completions for: {} at {:?}",
		uri,
		position
	);

	Completions::provide_completions_impl(
		application_handle,
		uri,
		position,
		context,
	)
	.await
}
