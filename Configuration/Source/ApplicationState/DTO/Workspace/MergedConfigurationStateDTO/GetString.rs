//! # LibraryMountain::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::GetString: GetString

impl Struct {
	/// Gets a string value from configuration with a default fallback.
	pub fn GetString(&self, Section:&str, Default:&str) -> String {
		self.GetValue(Some(Section)).as_str().unwrap_or(Default).to_string()
	}
}

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::dev_log;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct;
