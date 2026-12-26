//! # LibraryMountain::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::GetNumber: GetNumber

impl Struct {

	/// Gets a numeric value from configuration with a default fallback.
	pub fn GetNumber(&self, Section:&str, Default:f64) -> f64 {
		self.GetValue(Some(Section)).as_f64().unwrap_or(Default)
	}
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use crate::{
	ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct,
	dev_log,
};
