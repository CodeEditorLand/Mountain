//! # LibraryMountain::ProcessManagement::CocoonManagement::State::Record_Exit: record child exit
//!
//! ## Contract
//!
//! - `Fn(<Code>, <Signal>)`: records the child's exit so
//!   `extensionHostStarter:getExitInfo` can report the real code instead of the
//!   stub shape.
//!
//! ## Limits
//!
//! - In-memory only; a poisoned lock is recovered through `into_inner`.

/// Record the child's exit so `extensionHostStarter:getExitInfo` can report
/// the real code instead of the stub shape.
pub fn Fn(Code: Option<i32>, Signal: Option<String>) {
	let mut Guard = match super::LastExit::Const.lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	};

	*Guard = Some((Code, Signal));
}
