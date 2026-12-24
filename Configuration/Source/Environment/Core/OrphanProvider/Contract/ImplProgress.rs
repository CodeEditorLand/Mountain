//! # LibraryMountain::Environment::Core::OrphanProvider::Contract::ImplProgress: leaf

#[async_trait]
impl Progress::Trait for MountainEnvironment {
	/// Begins a progress report and returns its handle.
	async fn BeginProgress(
		&self,

		Location:Progress::DTO::ProgressLocation::Enum,

		Options:Value,
	) -> Result<u32, Error_Common::Enum> {
		let Services = &self.ApplicationState.Feature.MainThread.Services;

		let Handle = Services.NextProgressID.Next() as u32;

		Services.ProgressReports.Insert(
			Handle.to_string(),
			json!({
				"handle": Handle,
				"location": Location,
				"options": Options.clone(),
			}),
		);

		let Title = Options.get("title").and_then(Value::as_str).unwrap_or("");

		let Cancellable = Options
			.get("cancellable")
			.and_then(Value::as_bool)
			.unwrap_or(false);

		let _ = self.ApplicationHandle.emit_to(
			"main",
			"sky://progress/start",
			json!({
				"cancellable": Cancellable,
				"handle": Handle,
				"id": Handle.to_string(),
				"location": Location,
				"title": Title,
			}),
		);

		Ok(Handle)
	}

	/// Updates the stored progress report and mirrors it to Sky.
	async fn ReportProgress(
		&self,

		Handle:u32,

		Report:Value,
	) -> Result<(), Error_Common::Enum> {
		let Message =
			Report.get("message").and_then(Value::as_str).unwrap_or("");

		let Increment =
			Report.get("increment").and_then(Value::as_f64).unwrap_or(0.0);

		let Known = self
			.ApplicationState
			.Feature
			.MainThread
			.Services
			.ProgressReports
			.Update(&Handle.to_string(), |Entry| {
				if let Some(Object) = Entry.as_object_mut() {
					Object.insert("lastReport".to_string(), Report.clone());
				}
			});

		if Known {
			let _ = self.ApplicationHandle.emit_to(
				"main",
				"sky://notification/progress-update",
				json!({
					"id": Handle.to_string(),
					"increment": Increment,
					"message": Message,
				}),
			);
		}

		Ok(())
	}

	/// Removes the stored progress report and closes it in Sky.
	async fn EndProgress(&self, Handle:u32) -> Result<(), Error_Common::Enum> {
		let Removed = self
			.ApplicationState
			.Feature
			.MainThread
			.Services
			.ProgressReports
			.Remove(&Handle.to_string())
			.is_some();

		if Removed {
			let _ = self.ApplicationHandle.emit_to(
				"main",
				"sky://notification/progress-end",
				json!({ "id": Handle.to_string() }),
			);
		}

		Ok(())
	}
}

use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;
use Common::{
	Decoration,
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
	Progress,
	Terminal,
	UriHandler,
};
use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
