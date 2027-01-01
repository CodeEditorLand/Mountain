//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Themes::ThemesList: list the built-in color themes
//!
//! ## Contract
//!
//! - `Fn(<RunTime>) -> Result<Value, String>`: handles wire method
//!   `themes:list`; returns every built-in color theme (`Kind == "theme"`) from
//!   the generated `Generated_Asset_Tables::THEME_ROWS` table (`Maintain
//!   AssetTables`, projected from the Rest contribution fact and each
//!   extension's `package.nls.json`) as `{ id, label, kind }` entries: the
//!   manifest theme id, its localized label and the kind mapped from the
//!   manifest `uiTheme` (`vs` -> `light`, `vs-dark` -> `dark`, `hc-black` ->
//!   `highContrast`, `hc-light` -> `highContrastLight`; an absent or unknown
//!   base falls back to `dark`).
//! - `MUST` return `Ok`; the handler has no error path (mechanism: constant
//!   `Ok` body).
//!
//! ## Limits
//!
//! - Does not include themes contributed by installed extensions.
//! - Excludes `iconTheme` and `productIconTheme` rows; they are not color
//!   themes and are registered through the icon-theme fallback path.
//! - Ignores the run time (`_runtime`); no configuration or disk access.
//! - Entries carry no `type` or `semanticHighlighting` fields.

fn Kind_Of(UITheme:&str) -> &'static str {

	match UITheme {
		"vs" => "light",

		"vs-dark" => "dark",

		"hc-black" => "highContrast",

		"hc-light" => "highContrastLight",

		_ => "dark",
	}
}

fn Builtin_Themes() -> Vec<Value> {

	THEME_ROWS
		.iter()
		.filter(|Row| Row.Kind == "theme")
		.map(|Row| {
			json!({
				"id":Row.ID,
				"kind":Kind_Of(&Row.UITheme),
				"label":Row.Label,
			})
		})
		.collect()
}

/// Returns the built-in theme entries.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(_runtime:Arc<ApplicationRunTime>) -> Result<Value, String> {

	Ok(json!(Builtin_Themes()))
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn Lists_Generated_Builtin_Color_Themes_With_Localized_Labels_And_Kind() {
		let Rows = Builtin_Themes();

		let Expected = THEME_ROWS
			.iter()
			.filter(|Row| Row.Kind == "theme")
			.count();

		assert_eq!(Rows.len(), Expected);

		assert!(Expected > 6, "generated table carries all built-in color themes");

		assert!(
			THEME_ROWS.iter().any(|Row| Row.Kind != "theme"),

			"fixture includes icon/product themes for the exclusion control"
		);

		for Row in &Rows {
			assert!(!Row["id"].as_str().unwrap_or("").is_empty());

			assert!(!Row["label"].as_str().unwrap_or("").is_empty());

			assert!(matches!(
				Row["kind"].as_str(),

				Some("dark" | "light" | "highContrast" | "highContrastLight")
			));
		}

		let Find = |ID:&str| {
			Rows.iter()
				.find(|Row| Row["id"] == ID)
				.unwrap_or_else(|| panic!("missing built-in theme {ID}"))
		};

		assert_eq!(Find("Dark 2026")["kind"], "dark");

		assert_eq!(Find("Light 2026")["kind"], "light");

		assert_eq!(Find("Default High Contrast")["kind"], "highContrast");

		assert_eq!(
			Find("Default High Contrast")["label"],

			"Dark High Contrast"
		);

		assert_eq!(
			Find("Default High Contrast Light")["kind"],

			"highContrastLight"
		);

		assert_eq!(
			Find("Default High Contrast Light")["label"],

			"Light High Contrast"
		);

		// Icon/product themes and the former hard-coded legacy ids stay out of
		// the color-theme list; the workbench reads manifest ids.
		for ID in [
			"vs-minimal",

			"vscode-modern-icons",

			"Test Product Icons",

			"Default Dark Modern",

			"High Contrast",
		] {
			assert!(
				Rows.iter().all(|Row| Row["id"] != ID),

				"{ID} must not be listed as a color theme"
			);
		}

		assert_eq!(Kind_Of(""), "dark");

		assert_eq!(Kind_Of("unexpected"), "dark");
	}
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;

use crate::Generated_Asset_Tables::THEME_ROWS;
