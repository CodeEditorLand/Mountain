//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Reactor::StartOutcome: StartOutcome
//!
//! ## Contract
//!
//! - `ReactorStartOutcome`: result of the typed `Start` command. `Name` and
//!   `PID` mirror the terminal identity read by `localPty:start`; `Replay`
//!   carries the bytes the actor decided to replay under its atomic
//!   started/pending handoff.
//! - `Replay` is empty when the terminal was already started, and also empty
//!   under `ReactorTerminal` because the replay shard owns that decision there.
//!
//! ## Limits
//!
//! - `PID` is `0` when the terminal has no recorded OS process identifier,
//!   matching the default `unwrap_or(0)` call site.

/// Outcome of the registry's `Start` command.
pub struct ReactorStartOutcome {
	/// Terminal display name copied from the stored DTO.
	pub Name: String,

	/// OS process identifier, or `0` when absent.
	pub PID: u32,

	/// Bytes to replay to the workbench; empty when already started.
	pub Replay: Vec<u8>,
}
