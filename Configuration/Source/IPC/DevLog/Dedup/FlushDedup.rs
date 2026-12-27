//! # LibraryMountain::IPC::DevLog::Dedup::FlushDedup: flush the duplicate counter
//!
//! ## Contract
//!
//! - `Fn()`: when `DedupState::Const` has `Count > 1`, prints and mirrors a `
//!   (xN)` tail line; then clears `LastKey` and resets `Count` to `0`.
//! - Refuses to block on a contended dedup lock (mechanism: `try_lock` early
//!   return), skipping the cosmetic tail.
//!
//! ## Limits
//!
//! - A contended flush drops the pending tail rather than retrying; no log line
//!   is lost, only the `(xN)` suffix.
//! - Does not print anything when `Count` is `0` or `1`.

/// Emit the pending `(xN)` tail if needed and clear the dedup slot.
pub fn Fn() {
	// Use `try_lock` instead of `lock` so a contended flush (another
	// dev_log! call holding the mutex) simply skips the dedup tail rather
	// than parking the Tokio worker thread. The dedup compression is
	// cosmetic; missing one flush never loses a log line.
	let Ok(mut State) = DedupState::Const.try_lock() else {
		return;
	};

	if State.Count > 1 {
		let Tail = format!("  (x{})", State.Count);

		let _ = std::io::Write::write_fmt(
			&mut std::io::stderr(),
			format_args!("{}\n", Tail),
		);

		WriteToFile::Fn(&Tail);
	}

	State.LastKey.clear();

	State.Count = 0;
}

use crate::IPC::DevLog::{Dedup::DedupState, Sink::WriteToFile};
