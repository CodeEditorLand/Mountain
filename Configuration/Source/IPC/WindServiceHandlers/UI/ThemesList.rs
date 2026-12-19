//! # Mountain::IPC::WindServiceHandlers::UI::ThemesList: list the built-in color themes
//!
//! ## Contract
//!
//! - `Fn(<RunTime>) -> Result<Value, String>`: handles wire method
//!   `themes:list`; returns six hard-coded `{ id, label, kind }` entries
//!   (Default Dark Modern, Default Light Modern, Default Dark+, Default Light+,
//!   High Contrast, High Contrast Light).
//! - `MUST` return `Ok`; the handler has no error path (mechanism: constant
//!   `Ok` body).
//!
//! ## Limits
//!
//! - Does not include themes contributed by installed extensions.
//! - Ignores the run time (`_runtime`); no configuration or disk access.
//! - Entries carry no `type` or `semanticHighlighting` fields.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

/// Returns the built-in theme entries.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(_runtime:Arc<ApplicationRunTime>) -> Result<Value, String> {
	let Themes = vec![
		json!({ "id": "Default Dark Modern", "label": "Default Dark Modern", "kind": "dark" }),
		json!({ "id": "Default Light Modern", "label": "Default Light Modern", "kind": "light" }),
		json!({ "id": "Default Dark+", "label": "Default Dark+", "kind": "dark" }),
		json!({ "id": "Default Light+", "label": "Default Light+", "kind": "light" }),
		json!({ "id": "High Contrast", "label": "High Contrast", "kind": "highContrast" }),
		json!({ "id": "High Contrast Light", "label": "High Contrast Light", "kind": "highContrastLight" }),
	];

	Ok(json!(Themes))
}
