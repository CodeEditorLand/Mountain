//! # LibraryMountain::ProcessManagement::CocoonManagement::State::Last_Exit: read the last exit
//!
//! ## Contract
//!
//! - `Fn() -> Option<(Option<i32>, Option<String>)>`: the last recorded exit,
//!   when the child has exited at least once.
//!
//! ## Limits
//!
//! - In-memory only; a poisoned lock is recovered through `into_inner`.

/// The last recorded exit, when the child has exited at least once.
pub fn Fn() -> Option<(Option<i32>, Option<String>)> {

	(match super::LastExit::Const.lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	})
	.clone()
}
