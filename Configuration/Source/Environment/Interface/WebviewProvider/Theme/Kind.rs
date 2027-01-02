//! # LibraryMountain::Environment::Interface::WebviewProvider::Theme::Kind: returns the theme kind for a newly created webview panel

/// Returns the theme kind for a newly created webview panel.
pub(crate) async fn Fn(env: &MountainEnvironment) -> String {
	match env
		.GetConfigurationValue(
			Some("workbench.colorTheme".to_string()),
			Overrides::DTOOverrides::default(),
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

use Common::Configuration::{
	DTO::Overrides,
	Provider::ConfigurationProvider as _,
};
use serde_json::Value;

use super::{
	super::super::super::super::MountainEnvironment::MountainEnvironment,
	Classify,
};
use crate::dev_log;
