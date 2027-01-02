//! # LibraryMountain::Environment::Core::OrphanProvider::Contract::ImplProgress: begins a progress report and returns its handle

#[async_trait]
impl Progress::WorkbenchProgress for MountainEnvironment {
	/// Begins a progress report and returns its handle.
	async fn BeginProgress(
		&self,

		Location: Progress::DTO::ProgressLocation::DTOProgressLocation,

		Options: Value,
	) -> Result<u32, Error_Common::ErrorCommon> {
		let Services = &self.ApplicationState.Feature.MainThread.Services;

		let Handle = crate::MainThreadNext!(Services.NextProgressID) as u32;

		crate::MainThreadWrite!(
			Services.ProgressReports,
			Insert(
				Handle.to_string(),
				json!({
					"handle": Handle,
					"location": Location,
					"options": Options.clone(),
				}),
			)
		);

		if let Err(Error) = self.ApplicationHandle.emit_to(
			"main",
			"sky://progress/start",
			json!({
				"cancellable": Options
			.get("cancellable")
			.and_then(Value::as_bool)
			.unwrap_or(false),
				"handle": Handle,
				"id": Handle.to_string(),
				"location": Location,
				"title": Options.get("title").and_then(Value::as_str).unwrap_or(""),
			}),
		) {
			crate::dev_log!(
				"progress",
				"warn: [Progress] sky://progress/start emit failed handle={}: {}",
				Handle,
				Error
			);
		}

		Ok(Handle)
	}

	/// Updates the stored progress report and mirrors it to Sky.
	async fn ReportProgress(
		&self,

		Handle: u32,

		Report: Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		let Message =
			Report.get("message").and_then(Value::as_str).unwrap_or("");

		// The reactor command closure owns its captures; keep `Report` for the
		// notification payload below.
		let ReportForUpdate = Report.clone();

		let Known = crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Services.ProgressReports,
			Update(&Handle.to_string(), move |Entry| {
				if let Some(Object) = Entry.as_object_mut() {
					Object.insert(
						"lastReport".to_string(),
						ReportForUpdate.clone(),
					);
				}
			})
		);

		if Known {
			if let Err(Error) = self.ApplicationHandle.emit_to(
				"main",
				"sky://notification/progress-update",
				json!({
					"id": Handle.to_string(),
					"increment": M!(Float(Report, "increment", 0.0)),
					"message": Message,
				}),
			) {
				crate::dev_log!(
					"progress",
					"warn: [Progress] sky://notification/progress-update \
					 emit failed handle={}: {}",
					Handle,
					Error
				);
			}
		}

		Ok(())
	}

	/// Removes the stored progress report and closes it in Sky.
	async fn EndProgress(
		&self,

		Handle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		let Removed = crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Services.ProgressReports,
			Remove(&Handle.to_string())
		)
		.is_some();

		if Removed {
			if let Err(Error) = self.ApplicationHandle.emit_to(
				"main",
				"sky://notification/progress-end",
				json!({ "id": Handle.to_string() }),
			) {
				crate::dev_log!(
					"progress",
					"warn: [Progress] sky://notification/progress-end emit \
					 failed handle={}: {}",
					Handle,
					Error
				);
			}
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
	URIHandler,
};

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
