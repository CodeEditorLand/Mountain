//! # LibraryMountain::Environment::Interface::WebviewProvider::Theme::Kind: fn

use Common::Configuration::{DTO::Overrides, Provider::Trait as _};
use serde_json::Value;
use super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
use super::Classify;

/// Returns the theme kind for a newly created webview panel.
pub(in crate::Environment::Interface::WebviewProvider) async fn Fn(env:&MountainEnvironment) -> String {
	match env
		.GetConfigurationValue(
			Some("workbench.colorTheme".to_string()),
			Overrides::Struct::default(),
		)
		.await
	{
		Ok(Value::String(ThemeID)) => Classify::Fn(&ThemeID).to_string(),

		Ok(_) => Classify::Fn("Default Dark Modern").to_string(),

		Err(Error) => {
			dev_log!(
				"extensions",
				"warn: [WebviewProvider] theme lookup failed: {}",
				Error
			);

			Classify::Fn("Default Dark Modern").to_string()
		},
	}
}
