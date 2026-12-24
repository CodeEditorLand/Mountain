


/// Natural-language support configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(in crate::IPC::WindServiceAdapters) struct Struct {
	/// Localized message table.
	pub messages:HashMap<String, String>,

	/// Selected language code.
	pub language:String,

	/// Available language code to display name map.
	pub available_languages:HashMap<String, String>,
}

use std::collections::HashMap;


use serde::{Deserialize, Serialize};

use crate::IPC::WindServiceAdapters::MountainSandboxConfiguration::NLSConfiguration::Struct as NLSConfiguration;
