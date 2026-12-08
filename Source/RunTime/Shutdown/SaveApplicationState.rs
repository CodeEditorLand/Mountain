//! Persist the global memento to disk before the runtime tears down. Creates
//! the parent directory if missing.

use CommonLibrary::Error::Common;

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

impl ApplicationRunTime {
	/// Saves application state.
	pub async fn SaveApplicationState(&self) -> Result<(), Common::Enum> {
		dev_log!(
			"lifecycle",
			"[ApplicationRunTime] Saving application state..."
		);

		let GlobalMementoGuard = self
			.Environment
			.ApplicationState
			.Configuration
			.MementoGlobalStorage
			.lock();

		let GlobalMementoPath =
			self.Environment.ApplicationState.GlobalMementoPath.lock().clone();

		match GlobalMementoPath.parent() {
			Some(Parent) => {
				if !Parent.exists() {
					std::fs::create_dir_all(Parent).map_err(|E| {
						Common::Enum::FileSystemIO {
							Path:Parent.to_path_buf(),
							Description:E.to_string(),
						}
					})?;
				}
			},

			None => {},
		}

		let MementoJSON = serde_json::to_string_pretty(&*GlobalMementoGuard)
			.map_err(|E| {
				Common::Enum::SerializationError { Description:E.to_string() }
			})?;

		std::fs::write(&GlobalMementoPath, MementoJSON).map_err(|E| {
			Common::Enum::FileSystemIO {
				Path:GlobalMementoPath.clone(),
				Description:E.to_string(),
			}
		})
	}
}
