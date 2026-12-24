//! # LibraryMountain::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::GetValue: GetValue

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::dev_log;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Support::MaxConfigurationDepth::Const as MaxConfigurationDepth;

impl Struct {
	/// Gets a specific value from the configuration using a dot-separated path.
	/// If the section is `None`, returns the entire configuration object.
	pub fn GetValue(&self, Section:Option<&str>) -> Value {
		match Section {
			Some(Path) => {
				let Depth = Path.matches('.').count();

				if Depth > MaxConfigurationDepth {
					dev_log!(
						"config",
						"warn: configuration path depth {} exceeds maximum of \
						 {}",
						Depth,
						MaxConfigurationDepth
					);

					return Value::Null;
				}

				Path.split('.')
					.try_fold(&self.Data, |Node, Key| Node.get(Key))
					.unwrap_or(&Value::Null)
					.clone()
			},

			None => self.Data.clone(),
		}
	}
}
