//! # Mountain::Command::LanguageFeature::MountainProvideDocumentHighlights
//!
//! ## What this is
//!
//! Tauri command `MountainProvideDocumentHighlights`: delegates symbol
//! occurrences to
//! `LanguageFeature::Highlights::provide_document_highlights_impl`.
//!
//! ## What it refuses
//!
//! - Nothing locally: errors from the implementation propagate.

use serde_json::Value;
use tauri::{AppHandle, Wry, command};

use crate::{Command::LanguageFeature::Highlights, dev_log};

#[command]
/// Mountains provide document highlights.
pub async fn MountainProvideDocumentHighlights(
	application_handle:AppHandle<Wry>,

	uri:String,

	position:Value,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"[Language Feature] Providing document highlights for: {} at {:?}",
		uri,
		position
	);

	Highlights::provide_document_highlights_impl(
		application_handle,
		uri,
		position,
	)
	.await
}
