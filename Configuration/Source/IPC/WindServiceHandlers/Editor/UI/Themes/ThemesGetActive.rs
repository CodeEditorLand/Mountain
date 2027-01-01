//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Themes::ThemesGetActive: report the active color theme
//!
//! ## Contract
//!
//! - `Fn(<RunTime>) -> Result<Value, String>`: handles wire method
//!   `themes:getColorTheme`; reads `workbench.colorTheme`, classifies the id
//!   and returns `{ id, label, kind, type, semanticHighlighting: false }` with
//!   `label` equal to `id`.
//! - `MUST` fall back to `"Default Dark Modern"` when the configured value is
//!   not a string (mechanism: `as_str().unwrap_or(...)`).
//! - `MUST` classify the id case-insensitively: `high contrast light` ->
//!   `highContrastLight` (4), `high contrast` -> `highContrast` (3), `light` ->
//!   `light` (1), otherwise `dark` (2) (mechanism: ordered `if` chain on
//!   `to_lowercase()`).
//! - Refuses a configuration lookup failure by returning `"themes:getActive
//!   failed: <error>"` (mechanism: `M!`/`Context` and `Result`).
//!
//! ## Limits
//!
//! - Classification is a substring heuristic over the id; it does not read
//!   theme metadata from installed extensions.
//! - `semanticHighlighting` is always `false`.

/// Returns the active color theme's id, kind and numeric type.
///
/// # Errors
///
/// Returns `themes:getActive failed: <error>` when the configuration lookup
/// fails.
pub async fn Fn(RunTime: Arc<ApplicationRunTime>) -> Result<Value, String> {
	let ThemeID = M!(RunTime
		.Environment
		.GetConfigurationValue(
			Some("workbench.colorTheme".to_string()),

			Overrides::DTOOverrides::default(),
		)
		.await
		|> Context("themes:getActive failed"))?;

	let ID = ThemeID.as_str().unwrap_or("Default Dark Modern").to_string();

	let (Kind, TypeNum) = if ID.to_lowercase().contains("high contrast light") {
		("highContrastLight", 4u8)
	} else if ID.to_lowercase().contains("high contrast") {
		("highContrast", 3u8)
	} else if ID.to_lowercase().contains("light") {
		("light", 1u8)
	} else {
		("dark", 2u8)
	};

	use Common::Configuration::{
		DTO::Overrides::DTOOverrides,
		Provider::ConfigurationProvider as _,
	};

	Ok(json!({
		"id": ID,
		"kind": Kind,
		"label": ID,
		"semanticHighlighting": false,
		"type": TypeNum,
	}))
}

use std::sync::Arc;

use Common::Configuration::DTO::Overrides;
use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
