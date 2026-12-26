//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Themes::ThemesList: list the built-in color themes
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

/// Returns the built-in theme entries.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(_runtime:Arc<ApplicationRunTime>) -> Result<Value, String> {

	Ok(json!(vec![
		json!({ "id": "Default Dark Modern", "kind": "dark", "label": "Default Dark Modern" }),

		json!({ "id": "Default Light Modern", "kind": "light", "label": "Default Light Modern" }),

		json!({ "id": "Default Dark+", "kind": "dark", "label": "Default Dark+" }),

		json!({ "id": "Default Light+", "kind": "light", "label": "Default Light+" }),

		json!({ "id": "High Contrast", "kind": "highContrast", "label": "High Contrast" }),

		json!({ "id": "High Contrast Light", "kind": "highContrastLight", "label": "High Contrast Light" }),
	]))
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;
