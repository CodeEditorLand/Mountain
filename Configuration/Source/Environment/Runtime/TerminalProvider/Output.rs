//! # LibraryMountain::Environment::Runtime::TerminalProvider::Output: category router
//!
//! Two replay-storage modes share these leaves:
//!
//! - Default: a process-wide `BBTreeMap<u64, Vec<u8>>` (`OutputBuffer` /
//!   `TerminalOutputBuffer`), appended synchronously and drained to the newest
//!   `MaxBufferedBytes`.
//! - `ReactorTerminal` (opt-in): sharded typed replay reactors (`ReplayShard` /
//!   `ReplayRouter`) whose rings keep the newest `MaxBufferedBytes` and whose
//!   shard owns the atomic append/start handoff; the public replay functions
//!   become async and route terminal ids to a shard mailbox.

pub mod AppendTerminalOutput;

pub mod Fn;

#[cfg(feature = "ReactorTerminal")]
pub mod ForgetTerminalOutputBuffer;

pub mod MaxBufferedBytes;

#[cfg(not(feature = "ReactorTerminal"))]
pub mod OutputBuffer;

#[cfg(feature = "ReactorTerminal")]
pub mod ReplayRouter;

#[cfg(feature = "ReactorTerminal")]
pub mod ReplayShard;

pub mod RemoveTerminalOutputBuffer;

#[cfg(not(feature = "ReactorTerminal"))]
pub mod TerminalOutputBuffer;
