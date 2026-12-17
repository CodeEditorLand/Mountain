//! # Mountain::Command::LanguageFeature::MountainProvideReferences
//!
//! ## What this is
//!
//! Tauri command `MountainProvideReferences`: finds all references to a symbol,
//! delegating to `LanguageFeature::References::provide_references_impl`.
//!
//! ## What it refuses
//!
//! - Nothing locally: errors from the implementation propagate as strings.

use serde_json::Value;
use tauri::{AppHandle, Wry, command};

use crate::{Command::LanguageFeature::References, dev_log};

#[command]
/// Mountains provide references.
pub async fn MountainProvideReferences(
	application_handle:AppHandle<Wry>,

	uri:String,

	position:Value,

	context:Value,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"[Language Feature] Providing references for: {} at {:?}",
		uri,
		position
	);

	References::provide_references_impl(
		application_handle,
		uri,
		position,
		context,
	)
	.await
}
