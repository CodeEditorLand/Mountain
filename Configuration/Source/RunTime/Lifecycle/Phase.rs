//! # LibraryMountain::RunTime::Lifecycle::Phase: the canonical ordered reload/restart phases
//!
//! ## Contract
//!
//! - `Phase::ALL` is the single authored order: `Quiesce` -> `Save_Persistence`
//!   -> `Stop_Process_Supervisor` -> `Release_Session_Scope` -> `Start` ->
//!   `Readiness` -> `Restore`.
//! - `Phase::Label` returns the stable lowercase label for logs and records;
//!   `Phase::Index` returns the canonical position.
//! - A flow plan (`Flow::Phases`) is a strictly ordered subsequence of
//!   `Phase::ALL`; no flow may skip backwards or reorder phases.
//!
//! ## Limits
//!
//! - Pure data: the phase enum performs no effect and holds no state.

/// One canonical phase of a reload/restart lifecycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Phase {

	/// Stop admitting new work and let in-flight work drain.
	Quiesce,

	/// Flush queued persistence writes through `Hosted::Persistence`.
	Save_Persistence,

	/// Stop the named `Hosted::Platform::Process` supervisor child.
	Stop_Process_Supervisor,

	/// Release generation-fenced `Hosted::SessionScope` state.
	Release_Session_Scope,

	/// Start the next generation of the affected owner.
	Start,

	/// Wait for the started generation to become ready.
	Readiness,

	/// Restore state that the new generation reads after readiness.
	Restore,
}

impl Phase {

	/// The single canonical phase order.
	pub const ALL:[Phase; 7] = [
		Self::Quiesce,

		Self::Save_Persistence,

		Self::Stop_Process_Supervisor,

		Self::Release_Session_Scope,

		Self::Start,

		Self::Readiness,

		Self::Restore,
	];

	/// Stable lowercase label used in logs and records.
	pub const fn Label(&self) -> &'static str {
		match self {
			Self::Quiesce => "quiesce",

			Self::Save_Persistence => "save-persistence",

			Self::Stop_Process_Supervisor => "stop-process-supervisor",

			Self::Release_Session_Scope => "release-session-scope",

			Self::Start => "start",

			Self::Readiness => "readiness",

			Self::Restore => "restore",
		}
	}

	/// Canonical position in `Phase::ALL`.
	pub const fn Index(&self) -> usize {
		match self {
			Self::Quiesce => 0,

			Self::Save_Persistence => 1,

			Self::Stop_Process_Supervisor => 2,

			Self::Release_Session_Scope => 3,

			Self::Start => 4,

			Self::Readiness => 5,

			Self::Restore => 6,
		}
	}
}
