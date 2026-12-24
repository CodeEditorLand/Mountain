//! # LibraryMountain::Environment::Interface::WebviewProvider::Theme::Classify: fn

use Common::Configuration::{DTO::Overrides, Provider::Trait as _};
use serde_json::Value;
use super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;

/// Classifies a color-theme id into the workbench's theme-kind vocabulary.
pub(in crate::Environment::Interface::WebviewProvider) fn Fn(ID:&str) -> &'static str {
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
