//! # MountainComposition::Tauri::Asset_Proactor::Handle::Materialize: materialize Base by awaiting the typed report

impl super::Struct {
	/// Materialize `Base` (copy + embed/prune/validate/manifest), awaiting the
	/// typed report.
	///
	/// # Errors
	///
	/// Returns a typed `Failure` for copy/embed/plan failures, cancellation,
	/// timeout, stale invalidation or a capacity/shutdown refusal.
	pub async fn Materialize(
		&self,

		Base: impl Into<PathBuf>,
	) -> Result<Report, Failure> {
		self.Run(Base, Mode::Materialize).await
	}
}

use std::path::PathBuf;

use crate::Tauri::Asset_Proactor::Outcome::{
	Failure::Struct as Failure,
	Report::Struct as Report,
};
use crate::Tauri::Asset_Proactor::Vocabulary::Mode::Enum as Mode;
