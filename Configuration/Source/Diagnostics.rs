//! # LibraryMountain::Diagnostics: standardized cfg-gated instrumentation
//!
//! ## Contract
//!
//! - `Macro::DebugLog` (`debug_log!`), `Macro::ResearchPreview`
//!   (`ResearchPreview!`), `Macro::OTelSpan` (`otel_span!`) and
//!   `Macro::OTelEvent` (`otel_event!`): the instrumentation macros (see
//!   `Macro` for their full contracts).
//! - `Gate`: the runtime gates (`DebugEnabled`, `ResearchPreviewEnabled`,
//!   `TelemetryEnabled`, `EnvTruthy`, `TraceAllows`, `TraceTagEnabled`,
//!   `SpanTag`).
//! - `Write`: the stderr/session-file writers (`DebugWrite`,
//!   `ResearchPreviewWrite`).
//! - `Emit`: the OTLP span/event emitters (`EmitSpan`, `EmitEvent`,
//!   `EmissionAllowed`).
//! - `NowNano`: the span start timestamp.
//! - `MUST` keep the existing span naming conventions: `lifecycle:*`,
//!   `extensions:*`, dotted IPC names (`webview.postMessage`), and the
//!   standardized `mountain:<subsystem>:<verb>` names for parity probes.
//! - `MUST NOT` own the observation pipe: emission goes through
//!   `Substrate/Console`'s neutral `Telemetry` API, so a probe harness or a
//!   generated stub can emit the same events without importing this module.
//!
//! ## Limits
//!
//! - `DebugEnabled` / `ResearchPreviewEnabled` / `TelemetryEnabled` are runtime
//!   gates on top of the compile-time features; a feature-on build still emits
//!   nothing when the runtime gate is off.
//! - `ResearchPreview` is implied by `DebugREPL` (the in-process debugger
//!   feature); both are off by default.
//! - `Telemetry` spans are refused in release builds by `Emit::EmissionAllowed`
//!   regardless of this module's runtime gate.
//! - Event spans have zero duration (`start == end`) because the OTLP emission
//!   path carries only start/end nanoseconds.
//!
//! ## Runtime gates
//!
//! - `Trace`: comma-separated tags, as in `IPC::DevLog::IsEnabled`; `all`
//!   enables everything, `otel` / `telemetry` enable every span, and a tag
//!   matches a span when it equals the span name or its leading segment (`tile`
//!   matches `mountain:tile:dispatch`, `lifecycle` matches
//!   `lifecycle:config:initialize`). For telemetry, an unset/empty `Trace`
//!   means "emit" so feature-on builds keep their existing behaviour.
//! - `RUST_LOG`: parsed as a `log::LevelFilter`; `debug`/`trace` enable
//!   `debug_log!`, an unset `RUST_LOG` allows it in debug builds (matching
//!   `Binary::Initialize::LogLevel::Resolve`), and `info`/`warn`/`error`/`off`
//!   suppress it.
//! - `DebugLog`: truthy (`1`/`on`/`true`/`yes`) forces `debug_log!` on.
//! - `ResearchPreview` / `DebugREPL`: truthy enables `ResearchPreview!`.
//! - `Trace=research` or `Trace=research-preview` enables `ResearchPreview!`
//!   without the environment flag.
//! - The variable spellings (`Trace`, `RUST_LOG`, `DebugLog`,
//!   `ResearchPreview`) are owned by `Common::Probe::Diagnostics`; these gates
//!   reference its constants rather than re-typing the literals.
//!
//! ## Hierarchy
//!
//! - `Gate`: runtime gates.
//! - `Write`: line writers.
//! - `Emit`: OTLP span/event emitters.
//! - `NowNano`: span start timestamp.
//! - `Macro`: instrumentation macros.

#[macro_use]
pub mod Macro;

pub mod Emit;

pub mod Gate;

pub mod NowNano;

pub mod Write;
