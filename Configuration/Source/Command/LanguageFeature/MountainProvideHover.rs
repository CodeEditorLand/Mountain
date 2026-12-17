//! # Mountain::Command::LanguageFeature::MountainProvideHover
//!
//! ## What this is
//!
//! Tauri command `MountainProvideHover` (hover at cursor): delegates to
//! `LanguageFeature::Hover::provide_hover_impl` with the URI and position.
//!
//! ## What it refuses
//!
//! - Nothing locally: errors from the implementation propagate.

use serde_json::Value;
use tauri::{AppHandle, Wry, command};

use crate::{Command::LanguageFeature::Hover, dev_log};

#[command]
/// Mountains provide hover.
pub async fn MountainProvideHover(
	application_handle:AppHandle<Wry>,

	uri:String,

	position:Value,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"[Language Feature] Providing hover for: {} at {:?}",
		uri,
		position
	);

	Hover::provide_hover_impl(application_handle, uri, position).await
}
