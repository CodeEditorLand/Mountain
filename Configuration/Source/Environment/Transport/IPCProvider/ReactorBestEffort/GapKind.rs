//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::GapKind: why a notification was not delivered
//!
//! ## Contract
//!
//! - `Dropped` MUST mean the job was evicted from a full per-sidecar lane.
//! - `Failed` MUST mean the job exhausted its bounded delivery attempts.
//! - `as_str` MUST return `"dropped"` or `"failed"`.
//!
//! ## Limits
//!
//! - A label only; it carries no job payload or error text.

/// Why a notification was recorded in the gap ring.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GapKind {

	/// The job was evicted from a full per-sidecar lane (drop-oldest).
	Dropped,

	/// The job exhausted its bounded delivery attempts.
	Failed,
}

impl GapKind {

	/// The lowercase label of this gap kind.
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Dropped => "dropped",

			Self::Failed => "failed",
		}
	}
}

impl std::fmt::Display for GapKind {

	fn fmt(&self, formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		formatter.write_str(self.as_str())
	}
}
