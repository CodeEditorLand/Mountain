//! # LibraryMountain::Binary::Host::SingleInstance::Lock::Release: release the lockfile
//!
//! ## Contract
//!
//! - `Fn()`: takes the recorded owned lockfile (idempotent), removes it through
//!   `ReleaseOwned::Fn` when the token still matches, and logs the release.
//!
//! ## Limits
//!
//! - No-op when nothing is recorded; removal errors are ignored.

use super::ReleaseOwned;
use super::State::OwnedSlot;
use crate::dev_log;

/// Releases the recorded lockfile (idempotent). Called by `Guard::drop` and by
/// the shutdown exit funnel before `std::process::exit`.
pub fn Fn() {
	let Taken = OwnedSlot::Fn().lock().take();

	if let Some(Entry) = Taken {
		ReleaseOwned::Fn(&Entry.Path, &Entry.Token);

		dev_log!(
			"lifecycle",
			"[SingleInstance] Released lockfile {}",
			Entry.Path.display()
		);
	}
}
