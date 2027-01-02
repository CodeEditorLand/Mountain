//! # MountainComposition::Tauri::Asset_Proactor::Vocabulary::Phase: the job phase published in Job_View

/// The job phase published in `Job_View`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	/// The plan walk is in flight.
	Planning,

	/// Per-file copies are pending or in flight.
	Copying,

	/// Every file settled; the embed stage is awaiting dispatch or in flight.
	Embedding,

	/// Terminal (only visible while a job is being finalized).
	Settled,
}
