//! # LibraryMountain::Environment::WebviewProvider::Theme: webview theme classification
//!
//! ## Contract
//!
//! - `Classify(<ID>) -> &'static str`: classifies a color-theme id
//!   case-insensitively in this order: `high contrast light` ->
//!   `"highContrastLight"`, `high contrast` -> `"highContrast"`, `light` ->
//!   `"light"`, otherwise `"dark"`.
//! - `Kind(<Environment>) -> String`: reads `workbench.colorTheme` through
//!   `Configuration::Provider::Trait::GetConfigurationValue` and returns
//!   `Classify` of the id; a non-string value or a lookup failure falls back
//!   to `"Default Dark Modern"` (`"dark"`).
//! - Refuses a configuration lookup failure by logging a warning and falling
//!   back to dark (mechanism: `match` on the `Result`).
//!
//! ## Limits
//!
//! - Classification is a substring heuristic over the theme id; it does not
//!   read theme metadata or the effective color map from the workbench.
//! - The value is a snapshot taken when a panel is created; live theme changes
//!   still arrive through the workbench's `sky://webview/theme-update` event.

use Common::Configuration::{DTO::Overrides, Provider::Trait as _};
use serde_json::Value;

use super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;

/// Classifies a color-theme id into the workbench's theme-kind vocabulary.
pub(super) fn Classify(ID:&str) -> &'static str {
	let Lower = ID.to_lowercase();

	if Lower.contains("high contrast light") {
		"highContrastLight"
	} else if Lower.contains("high contrast") {
		"highContrast"
	} else if Lower.contains("light") {
		"light"
	} else {
		"dark"
	}
}

/// Returns the theme kind for a newly created webview panel.
pub(super) async fn Kind(env:&MountainEnvironment) -> String {
	match env
		.GetConfigurationValue(
			Some("workbench.colorTheme".to_string()),
			Overrides::Struct::default(),
		)
		.await
	{
		Ok(Value::String(ThemeID)) => Classify(&ThemeID).to_string(),

		Ok(_) => Classify("Default Dark Modern").to_string(),

		Err(Error) => {
			dev_log!(
				"extensions",
				"warn: [WebviewProvider] theme lookup failed: {}",
				Error
			);

			Classify("Default Dark Modern").to_string()
		},
	}
}

#[cfg(test)]
mod Test {
	use super::Classify;

	/// The theme-id heuristic is case-insensitive and ordered from the most
	/// specific high-contrast spelling down to dark.
	#[test]
	fn classifies_theme_ids() {
		assert_eq!(Classify("High Contrast Light"), "highContrastLight");

		assert_eq!(Classify("Default High Contrast"), "highContrast");

		assert_eq!(Classify("Visual Studio Light"), "light");

		assert_eq!(Classify("Default Dark Modern"), "dark");

		assert_eq!(Classify("Some Unknown Theme"), "dark");
	}
}
