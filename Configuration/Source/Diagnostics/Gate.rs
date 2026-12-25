//! # LibraryMountain::Diagnostics::Gate: runtime instrumentation gates
//!
//! ## Contract
//!
//! - `EnvTruthy::Fn(Name)`: whether an environment variable is truthy
//!   (`1`/`on`/`true`/`yes`).
//! - `TraceAllows::Fn(Tag, DefaultWhenUnset)`: whether a `Trace` tag selects
//!   `Tag`.
//! - `TraceTagEnabled::Fn(Tag)`: whether `Tag` is selected by the existing
//!   `dev_log!` `Trace` rules.
//! - `SpanTag::Fn(Name)`: the leading tag of a span name.
//! - `DebugEnabled::Fn(Tag)`, `ResearchPreviewEnabled::Fn()`,
//!   `TelemetryEnabled::Fn(Name)`: the runtime gates for `debug_log!`,
//!   `ResearchPreview!` and `otel_span!`/`otel_event!`.
//! - `MUST` reference the `Common::Probe::Diagnostics` variable constants
//!   rather than re-typing the literals.
//!
//! ## Limits
//!
//! - Each gate is a runtime gate on top of its compile-time feature; a
//!   feature-on build still emits nothing when the runtime gate is off.
//! - Nothing at this level: declaration file; the children own each gate.

pub mod DebugEnabled;

pub mod EnvTruthy;

pub mod ResearchPreviewEnabled;

pub mod SpanTag;

pub mod TelemetryEnabled;

pub mod TraceAllows;

pub mod TraceTagEnabled;
