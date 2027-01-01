//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::TerminalDataEvent: borrowed sky://terminal/data payload
//!
//! ## Contract
//!
//! - `ImplTerminalProviderTerminalDataEvent`: borrowed `sky://terminal/data`
//!   payload for the Reactor fan-out path; serializes to the exact `{ "data":
//!   <string>, "id": <u64> }` object shape the UI xterm renderer already
//!   consumes, without allocating a `serde_json::Value` or copying the chunk.
//!
//! ## Limits
//!
//! - One leaf of `ImplTerminalProvider`; compiled only with the
//!   `ReactorTerminalFanout` feature.

/// Borrowed `sky://terminal/data` payload for the Reactor fan-out path.
#[derive(Clone, serde::Serialize)]
pub(super) struct ImplTerminalProviderTerminalDataEvent<'a> {
	pub(super) data: &'a str,

	pub(super) id: u64,
}
