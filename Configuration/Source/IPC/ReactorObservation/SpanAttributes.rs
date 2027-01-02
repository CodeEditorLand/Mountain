//! # LibraryMountain::IPC::ReactorObservation::SpanAttributes: OTel-ready observation labels
//!
//! ## Contract
//!
//! - `SpanAttributes` is the structured, metadata-only description of the
//!   latest observation recorded for one command: `route`, `fidelity`,
//!   `result`, static `implementation` id and the `notification` flag.
//! - `Labels()` returns the four static `(key, value)` pairs an OTel span or
//!   telemetry exporter can attach without maintaining a second parity table:
//!   `ipc.route`, `ipc.fidelity`, `ipc.result` and `ipc.implementation`.
//! - `IsParity()` is true when `fidelity` counts as parity (`Exact` or
//!   `Equivalent`).
//! - It never holds arguments, payloads, error text or secrets.
//!
//! ## Limits
//!
//! - Labels are static enum spellings only; per-command detail lives in the
//!   bounded `Attributes` snapshot, keyed by the command name.

use Reactor::Routing::Fidelity::Fidelity;
use Reactor::Routing::ResultKind::ResultKind;
use Reactor::Routing::Route::Route;

/// Structured attributes of the latest observation for one command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpanAttributes {
	/// Route that ran, or `Unavailable` for a gap.
	pub route: Route,

	/// Declared fidelity of the route.
	pub fidelity: Fidelity,

	/// Outcome category recorded for the route.
	pub result: ResultKind,

	/// Static implementation id that ran, or `""` for a gap.
	pub implementation: &'static str,

	/// Whether the invocation was classified as a notification.
	pub notification: bool,
}

impl SpanAttributes {
	/// Static OTel-ready `(key, value)` pairs for this observation.
	pub fn Labels(&self) -> [(&'static str, &'static str); 4] {
		[
			("ipc.route", self.route.as_str()),
			("ipc.fidelity", self.fidelity.as_str()),
			("ipc.result", self.result.as_str()),
			("ipc.implementation", self.implementation),
		]
	}

	/// Whether the recorded fidelity counts as parity.
	pub fn IsParity(&self) -> bool { self.fidelity.counts_as_parity() }
}