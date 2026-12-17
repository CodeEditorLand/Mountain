//! # Mountain::RunTime::Shutdown::SaveApplicationState
//!
//! ## What this is
//!
//! Persists the global memento to disk before the runtime tears down, creating
//! the parent directory if missing.
//!
//! ## What it refuses
//!
//! - Directory, serialisation or write failures: `FileSystemIO` /
//!   `SerializationError` with the path and description.

use CommonLibrary::Error::Common;

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

impl ApplicationRunTime {
	/// Saves application state.
	pub async fn SaveApplicationState(&self) -> Result<(), Common::Enum> {
		dev_log!(
			"lifecycle",
			"[ApplicationRunTime] Saving application state..."
		);

		let GlobalMemento =
			self.Environment.ApplicationState.Configuration.GetGlobalMemento();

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

		let MementoJSON = serde_json::to_string_pretty(&GlobalMemento)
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
