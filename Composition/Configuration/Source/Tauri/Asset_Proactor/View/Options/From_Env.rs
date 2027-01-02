//! # MountainComposition::Tauri::Asset_Proactor::View::Options::From_Env: safe defaults with the copy-worker bound from the environment

impl super::Struct {
	/// The safe defaults with the copy-worker bound overlaid from
	/// `LAND_ASSET_WORKERS` through the Hosted memory-aware Asset budget
	/// (positive override clamped to CPU parallelism; zero, unset or invalid
	/// uses the adaptive default).
	pub fn From_Env() -> Self {
		let mut Options = Self::default();

		Options.Copy_Workers = Hosted::Execution::Worker::Resolve_Environment(
			Hosted::Execution::Worker::Workload::Asset,
			Hosted::Environment::Typed::ReadLandAssetWorkers(),
		);

		Options
	}
}
