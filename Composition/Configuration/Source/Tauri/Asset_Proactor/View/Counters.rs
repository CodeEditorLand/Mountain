//! # MountainComposition::Tauri::Asset_Proactor::View::Counters: lifecycle counters of one session

/// Lifecycle counters of one session, read into an immutable `Snapshot`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Struct {
	/// Jobs admitted (including coalesced starts onto an existing live job).
	pub Jobs_Submitted: u64,

	/// Jobs that settled `Completed`.
	pub Jobs_Completed: u64,

	/// Jobs that settled `Failed`.
	pub Jobs_Failed: u64,

	/// Jobs cancelled explicitly through `Cancel` and settled `Cancelled`.
	pub Jobs_Cancelled: u64,

	/// Jobs whose plan, file copy or stage exceeded `Options::Timeout`.
	pub Jobs_Timed_Out: u64,

	/// Live jobs superseded by `Invalidate` or `Shutdown`.
	pub Jobs_Invalidated: u64,

	/// Requests that joined an existing live job.
	pub Coalesced: u64,

	/// Requests refused because a lane, the job bound, `Max_Files` or
	/// shutdown refused them.
	pub Rejected: u64,

	/// Files in the accepted plans of admitted jobs.
	pub Files_Planned: u64,

	/// File copy operations admitted to `Operations`.
	pub Files_Submitted: u64,

	/// File copies written.
	pub Files_Copied: u64,

	/// File copies skipped unchanged.
	pub Files_Skipped: u64,

	/// File copies that failed.
	pub Files_Failed: u64,

	/// File copies settled `Cancelled`.
	pub Files_Cancelled: u64,

	/// File copies settled `Timed_Out`.
	pub Files_Timed_Out: u64,

	/// In-flight file copies superseded by `Invalidate` or `Shutdown`.
	pub Files_Invalidated: u64,

	/// Planned files never dispatched because their job stopped early.
	pub Files_Abandoned: u64,

	/// Bytes written by file copies.
	pub Bytes_Copied: u64,

	/// Bytes left untouched because unchanged.
	pub Bytes_Skipped: u64,

	/// Plan/embed stage operations admitted.
	pub Stages_Submitted: u64,

	/// Plan/embed stage operations that completed successfully.
	pub Stages_Completed: u64,

	/// Plan/embed stage operations that failed, timed out or were cancelled.
	pub Stages_Failed: u64,

	/// Completions ignored because their operation key or generation was no
	/// longer live.
	pub Stale: u64,
}
