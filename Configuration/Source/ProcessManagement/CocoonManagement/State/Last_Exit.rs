//! # LibraryMountain::ProcessManagement::CocoonManagement::State::Last_Exit: read the last exit
//!
//! ## Contract
//!
//! - `Fn() -> Option<(Option<i32>, Option<String>)>`: returns the last exit from the
//!   `"cocoon"` supervisor snapshot's `Last_Exit` facts as `(ExitCode, None)`.
//!
//! ## Limits
//!
//! - In-memory supervisor snapshot only; no mirror cell.

/// The last recorded exit, when the child has exited at least once.
pub fn Fn() -> Option<(Option<i32>, Option<String>)> {
	Hosted::Platform::Process::Supervisor::Runtime::Query::Snapshot::Fn("cocoon")
		.and_then(|Snapshot| Snapshot.Last_Exit)
		.map(|Facts| (Facts.ExitCode, None))
}
