//! Wire method: `themes:getColorTheme`.

use CommonLibrary::Configuration::DTO::Overrides;
use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {
	use CommonLibrary::Configuration::{
		Provider::Trait as _,
		DTO::Overrides::Struct,
	};

	let ThemeID = RunTime
		.Environment
		.GetConfigurationValue(
			Some("workbench.colorTheme".to_string()),
			Overrides::Struct::default(),
		)
		.await
		.map_err(|Error| format!("themes:getActive failed: {}", Error))?;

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

	Ok(json!({
		"id": ID,
		"label": ID,
		"kind": Kind,
		"type": TypeNum,
		"semanticHighlighting": false,
	}))
}
