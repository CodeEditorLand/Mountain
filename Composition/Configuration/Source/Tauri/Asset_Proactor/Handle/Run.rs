//! # MountainComposition::Tauri::Asset_Proactor::Handle::Run: run one materialization job in an explicit mode and await its typed report

impl super::Struct {
	/// Run one materialization job in an explicit `Mode` and await its typed
	/// report.
	///
	/// Records one `Maintain.Asset.Proactor` `Hosted::Stage` row with wall, CPU
	/// and peak working set for the Asset workload; telemetry is best-effort
	/// observation and never changes the returned report or failure.
	///
	/// # Errors
	///
	/// Returns a typed `Failure` for copy/embed/plan failures, cancellation,
	/// timeout, stale invalidation or a capacity/shutdown refusal.
	pub async fn Run(
		&self,

		Base: impl Into<PathBuf>,

		Mode: Mode,
	) -> Result<Report, Failure> {
		let Base = Base.into();

		let (Outcome, Measured) = Hosted::Stage::Measure_Async(async {
			let (Reply, Response) = oneshot::channel();

			self.Inner
				.Actor
				.send(Command::Start { Base, Mode, Reply })
				.await
				.map_err(|_| {
				Failure::Refused(
					Record_Kind::Rejected,
					String::from("asset proactor is closed"),
				)
			})?;

			Response.await.map_err(|_| {
				Failure::Refused(
					Record_Kind::Stale,
					String::from("asset proactor dropped the request"),
				)
			})
		})
		.await;

		let Detail = match &Outcome {
			Ok(Report) => {
				Hosted::Stage::Detail::New(
					Hosted::Stage::Cache_Status::Uncached,
					Hosted::Stage::Why_Rebuilt::Always_Run,
				)
				.With_Changed(Report.Copied > 0)
			},

			Err(_) => {
				Hosted::Stage::Detail::New(
					Hosted::Stage::Cache_Status::Uncached,
					Hosted::Stage::Why_Rebuilt::Unknown,
				)
				.With_Success(false)
			},
		};

		let _ = ::Generator::Stage::Record(
			"Maintain.Asset.Proactor",
			"Element/Mountain/Composition/Configuration/Source/Tauri/Asset_Proactor.rs",
			Measured,
			Detail,
		);

		Outcome
	}
}

use std::path::PathBuf;

use tokio::sync::oneshot;

use crate::Tauri::Asset_Proactor::Outcome::{
	Failure::Struct as Failure,
	Report::Struct as Report,
};
use crate::Tauri::Asset_Proactor::Protocol::Command::Enum as Command;
use crate::Tauri::Asset_Proactor::Vocabulary::{
	Mode::Enum as Mode,
	Record_Kind::Enum as Record_Kind,
};
