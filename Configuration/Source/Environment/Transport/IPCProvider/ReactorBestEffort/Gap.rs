//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::Gap: one bounded loss record
//!
//! ## Contract
//!
//! - `Gap` MUST record the `kind`, destination `sidecar`, `method`, human
//!   readable `detail`, attempts spent (`attempts`) and the monotonic
//!   `sequence` assigned when it was recorded.
//! - `Gap::new` MUST store every field unchanged.
//!
//! ## Limits
//!
//! - A value type only; it does not retain the dropped or failed parameters.
//! - `sequence` is per-process and saturates rather than wrapping.

/// One bounded gap-registry entry describing a lost notification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gap {
	/// Whether the notification was dropped by overflow or failed delivery.
	pub kind: super::GapKind,

	/// Destination sidecar identifier.
	pub sidecar: String,

	/// Notification method name.
	pub method: String,

	/// Human-readable overflow or delivery error detail.
	pub detail: String,

	/// Attempts spent before the job was lost (zero for an overflow drop).
	pub attempts: u32,

	/// Monotonic per-process sequence number assigned when recorded.
	pub sequence: u64,
}

impl Gap {
	/// Build a gap entry.
	pub fn new(
		kind: super::GapKind,

		sidecar: &str,

		method: &str,

		detail: impl Into<String>,

		attempts: u32,

		sequence: u64,
	) -> Self {
		Self {
			kind,

			sidecar: sidecar.to_string(),

			method: method.to_string(),

			detail: detail.into(),

			attempts,

			sequence,
		}
	}
}
