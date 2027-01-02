//! # LibraryMountain::Environment::Interface::WebviewProvider::Theme::Classify: classifies a color-theme id into the workbench's theme-kind vocabulary

/// Classifies a color-theme id into the workbench's theme-kind vocabulary.
pub(crate) fn Fn(ID: &str) -> &'static str {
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

use Common::Configuration::{
	DTO::Overrides,
	Provider::ConfigurationProvider as _,
};
use serde_json::Value;

use super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
