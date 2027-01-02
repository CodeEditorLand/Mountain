//! # MountainComposition::Tauri::Asset_Proactor::View::Options::Normalized: clamp every bound into its documented range

impl super::Struct {
	/// Clamp every bound into its documented range.
	pub(in crate::Tauri::Asset_Proactor) fn Normalized(mut self) -> Self {
		self.Capacity = self.Capacity.clamp(1, 4096);

		self.Completion_Capacity = self.Completion_Capacity.clamp(1, 4096);

		self.Copy_Workers = self
			.Copy_Workers
			.clamp(1, Hosted::Execution::Topology::MAX_WORKER_THREADS);

		self.Stage_Workers = self
			.Stage_Workers
			.clamp(1, Hosted::Execution::Topology::MAX_WORKER_THREADS);

		self.Max_Jobs = self.Max_Jobs.clamp(1, 16);

		self.Max_Files = self.Max_Files.clamp(1, 1_000_000);

		self.Ledger = self.Ledger.min(1024);

		self.Job_Ledger = self.Job_Ledger.min(256);

		self
	}
}
