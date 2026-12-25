//! # LibraryMountain::Diagnostics::Emit: OTLP span and event emission
//!
//! ## Contract
//!
//! - `EmitSpan::Fn(Name, StartNano, Attributes)`: emits one completed span
//!   through the host-neutral `Console::Telemetry::Span_Gated` pipe (tier
//!   `mountain`) when `Gate::TelemetryEnabled::Fn(Name)` holds and the Mountain
//!   build constants allow emission.
//! - `EmitEvent::Fn(Name, Attributes)`: emits a zero-duration span (a point
//!   event) through `Console::Telemetry::Event_Gated`, with the same gates.
//! - `MUST NOT` own the observation pipe: emission goes through
//!   `Substrate/Console`'s neutral `Telemetry` API.
//!
//! ## Limits
//!
//! - `Telemetry` spans are refused in release builds by `EmissionAllowed::Fn`
//!   regardless of the runtime gate.
//! - Event spans have zero duration (`start == end`) because the OTLP emission
//!   path carries only start/end nanoseconds.
//! - Nothing at this level: declaration file; the children own emission.

pub mod EmitEvent;

pub mod EmitSpan;

pub mod EmissionAllowed;
