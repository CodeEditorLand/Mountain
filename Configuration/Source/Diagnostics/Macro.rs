//! # LibraryMountain::Diagnostics::Macro: instrumentation macros
//!
//! ## Contract
//!
//! - `debug_log!(Tag, Format, Args...)`: expands to a `dev_log!`-formatted line
//!   (`[DEV:<TAG>] ...` plus the session file sink) only when the `Debug` Cargo
//!   feature is compiled in and `Gate::DebugEnabled::Fn(Tag)` holds; otherwise
//!   the call site compiles out to `()`.
//! - `ResearchPreview!(Tag, Format, Args...)`: expands to a `[PREVIEW:<TAG>]
//!   ...` line plus the session file sink only when the `ResearchPreview` Cargo
//!   feature is compiled in and `Gate::ResearchPreviewEnabled::Fn()` holds;
//!   otherwise it compiles out to `()`.
//! - `otel_span!(Name, StartNano[, Attributes])`: emits one completed span
//!   through the host-neutral
//!   `Console::Telemetry::Emit::Traces::Span_Gated::Fn` pipe (tier `mountain`)
//!   only when the `Telemetry` Cargo feature is compiled in,
//!   `Gate::TelemetryEnabled::Fn(Name)` holds and the Mountain build constants
//!   allow emission.
//! - `otel_event!(Name[, Attributes])`: emits a zero-duration span (a point
//!   event) through `Console::Telemetry::Emit::Events::Event_Gated::Fn`, with
//!   the same gates.
//! - Both macros resolve `Name` against the generated
//!   `Common::Generated::TelemetrySchema::Event` table through
//!   `EmitSpan::Checked` / `EmitEvent::Checked`, so an unknown event name is
//!   refused; call sites pass generated `Event::…Id()` and `OTelAttributes::…`
//!   constants instead of hand strings.
//! - `MUST` keep the existing span naming conventions: `lifecycle:*`,
//!   `extensions:*`, dotted IPC names (`webview.postMessage`), and the
//!   standardized `mountain:<subsystem>:<verb>` names for parity probes.
//!
//! ## Limits
//!
//! - `ResearchPreview` is implied by `DebugREPL` (the in-process debugger
//!   feature); both are off by default.
//! - Nothing at this level: declaration file; the children own each macro.

#[macro_use]
pub mod DebugLog;

#[macro_use]
pub mod OTelEvent;

#[macro_use]
pub mod OTelSpan;

#[macro_use]
pub mod ResearchPreview;
