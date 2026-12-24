//! # LibraryMountain::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::GetBool: GetBool

impl Struct {
	/// Gets a boolean value from configuration with a default fallback.
	pub fn GetBool(&self, Section:&str, Default:bool) -> bool {
		self.GetValue(Some(Section)).as_bool().unwrap_or(Default)
	}
}

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::dev_log;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct;
