//! # LibraryMountain::Diagnostics::Emit: OTLP span and event emission
//!
//! ## Contract
//!
//! - `EmitSpan::Fn(Name, StartNano, Attributes)`: emits one completed span
//!   through the host-neutral
//!   `Console::Telemetry::Emit::Traces::Span_Gated::Fn` pipe (tier `mountain`)
//!   when `Gate::TelemetryEnabled::Fn(Name)` holds and the Mountain build
//!   constants allow emission.
//! - `EmitEvent::Fn(Name, Attributes)`: emits a zero-duration span (a point
//!   event) through `Console::Telemetry::Emit::Events::Event_Gated::Fn`, with
//!   the same gates.
//! - `EmitSpan::Checked` / `EmitEvent::Checked`: the first-party
//!   instrumentation entry points used by `otel_span!` / `otel_event!`; they
//!   resolve `Name` against `Common::Generated::TelemetrySchema::Event` and
//!   refuse unknown events before the gates. `Fn` stays the generic boundary
//!   for the external telemetry RPC (`TelemetryService`) and the feature
//!   availability notices whose rows are not part of the generated schema.
//! - `EmitMetric::Fn(Name, Count, Sum, Attributes)`: emits one OTLP sum data
//!   point through `Console::Telemetry::Emit::Metrics::Metric_Gated::Fn`, with
//!   the same gates; an empty name is refused.
//! - `MUST NOT` own the observation pipe: emission goes through
//!   `Substrate/Console`'s neutral `Telemetry` API.
//!
//! ## Limits
//!
//! - `Telemetry` spans, events and metrics are refused in release builds by
//!   `EmissionAllowed::Fn` regardless of the runtime gate.
//! - Event spans have zero duration (`start == end`) because the OTLP emission
//!   path carries only start/end nanoseconds.
//! - Nothing at this level: declaration file; the children own emission.

pub mod EmitEvent;

pub mod EmitMetric;

pub mod EmitSpan;

pub mod EmissionAllowed;
