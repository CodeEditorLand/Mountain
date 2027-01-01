//! # LibraryMountain::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::GetString: GetString

impl WorkspaceMergedConfigurationStateDTO {
	/// Gets a string value from configuration with a default fallback.
	pub fn GetString(&self, Section: &str, Default: &str) -> String {
		self.GetValue(Some(Section)).as_str().unwrap_or(Default).to_string()
	}
}

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
	ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::WorkspaceMergedConfigurationStateDTO,
	dev_log,
};
