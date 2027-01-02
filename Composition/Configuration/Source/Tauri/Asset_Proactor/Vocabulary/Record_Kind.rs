//! # MountainComposition::Tauri::Asset_Proactor::Vocabulary::Record_Kind: closed outcome vocabulary of one job or stage ledger row

/// Closed outcome vocabulary of one job or stage ledger row and of
/// `Failure::Kind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	/// The job returned `Ok(Report)` / the stage succeeded.
	Completed,

	/// The job or stage failed (copy error, embed error, plan refusal,
	/// oversized plan).
	Failed,

	/// The job was cancelled or a stage settled `Cancelled`.
	Cancelled,

	/// The job or stage exceeded `Options::Timeout`.
	Timed_Out,

	/// A live job or operation was superseded by `Invalidate` or `Shutdown`.
	Invalidated,

	/// A completion arrived for an operation key or generation no longer
	/// live.
	Stale,

	/// An admission was refused by a bound, a lane or shutdown.
	Rejected,
}
