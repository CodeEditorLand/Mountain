//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::View::Publish: publish a fresh immutable view after every state transition

impl super::super::Struct {
	/// Publish a fresh immutable view after every state transition.
	pub(in crate::Tauri::Asset_Proactor::Session::Owner) fn Publish(&self) {
		let mut Progress: Vec<Job_View> = self
			.Jobs
			.values()
			.map(|Job| {
				Job_View {
					Job: Job.ID,

					Base: Job.Base.clone(),

					Mode: Job.Mode,

					Generation: Job.Generation,

					Phase: Job.Phase,

					Total_Files: Job.Total_Files,

					Settled_Files: Job.Files.len(),

					Pending_Files: Job.Pending.len(),

					In_Flight_Files: Job.In_Flight_Files,

					Copied: Job.Copied,

					Skipped_Unchanged: Job.Skipped_Unchanged,

					Failed: Job.Failed,

					Bytes_Copied: Job.Bytes_Copied,

					Waiters: Job.Waiters.len(),
				}
			})
			.collect();

		Progress.sort_by_key(|Each| Each.Job);

		let Copy_In_Flight = self
			.Flights
			.values()
			.filter(|Each| Each.Lane == Lane::Copy)
			.count();

		let Stage_In_Flight = self
			.Flights
			.values()
			.filter(|Each| Each.Lane == Lane::Stage)
			.count();

		let Pending_Files: usize =
			self.Jobs.values().map(|Job| Job.Pending.len()).sum();

		let Snapshot = Snapshot {
			Generation: self.Generation,

			Closed: self.Closed,

			Jobs_In_Flight: self.Jobs.len(),

			Files_In_Flight: Copy_In_Flight,

			Copy_In_Flight,

			Stage_In_Flight,

			Pending_Files,

			Progress,

			Counters: self.Counters,

			Ledger: self.Ledger.iter().cloned().collect(),

			Ledger_Dropped: self.Ledger.dropped(),

			Job_Ledger: self.Job_Ledger.iter().cloned().collect(),

			Job_Ledger_Dropped: self.Job_Ledger.dropped(),

			Runtime: self.Operations.as_ref().map(|Each| Each.metrics()),
		};

		self.View.publish(Arc::new(Snapshot));
	}
}

use std::sync::Arc;

use crate::Tauri::Asset_Proactor::View::{
	Job_View::Struct as Job_View,
	Snapshot::Struct as Snapshot,
};
use crate::Tauri::Asset_Proactor::Vocabulary::Lane::Enum as Lane;
