//! # LibraryMountain::Environment::Interface::WebviewProvider::Theme: webview theme classification
//!
//! ## Contract
//!
//! - `Classify(<ID>) -> &'static str`: classifies a color-theme id
//!   case-insensitively in this order: `high contrast light` ->
//!   `"highContrastLight"`, `high contrast` -> `"highContrast"`, `light` ->
//!   `"light"`, otherwise `"dark"`.
//! - `Kind(<Environment>) -> String`: reads `workbench.colorTheme` through
//!   `Configuration::Provider::Trait::GetConfigurationValue` and returns
//!   `Classify` of the id; a non-string value or a lookup failure falls back to
//!   `"Default Dark Modern"` (`"dark"`).
//! - Refuses a configuration lookup failure by logging a warning and falling
//!   back to dark (mechanism: `match` on the `Result`).
//!
//! ## Limits
//!
//! - Classification is a substring heuristic over the theme id; it does not
//!   read theme metadata or the effective color map from the workbench.
//! - The value is a snapshot taken when a panel is created; live theme changes
//!   still arrive through the workbench's `sky://webview/theme-update` event.

#[cfg(test)]
mod Test {
	/// The theme-id heuristic is case-insensitive and ordered from the most
	/// specific high-contrast spelling down to dark.
	#[test]
	fn classifies_theme_ids() {
		assert_eq!(Classify::Fn("High Contrast Light"), "highContrastLight");

		assert_eq!(Classify::Fn("Default High Contrast"), "highContrast");

		assert_eq!(Classify::Fn("Visual Studio Light"), "light");

		assert_eq!(Classify::Fn("Default Dark Modern"), "dark");

		assert_eq!(Classify::Fn("Some Unknown Theme"), "dark");
	}

	use super::Classify;
}

/// Classify.
#[path = "Theme/Classify.rs"]
pub mod Classify;

/// Kind.
#[path = "Theme/Kind.rs"]
pub mod Kind;

use Common::Configuration::{
	DTO::Overrides,
	Provider::ConfigurationProvider as _,
};
use serde_json::Value;

use super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
