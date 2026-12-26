//! # LibraryMountain::IPC::DevLog: tag-filtered dev logging
//!
//! ## Contract
//!
//! - Declares the helper modules `DebugOnce`, `EmitOTLPSpan`, `IsBenignEnoent`,
//!   `IsEnabled`, `IsShort`, `NowNano`, `SessionTimestamp`, the `Path` category
//!   (`AliasPath`, `AppDataPrefix`), the `Dedup` category (`DedupState`,
//!   `FlushDedup`), the `Sink` category (`WriteToFile`, `InitEager`) and the
//!   `MacroEnabled`/`MacroStub` macro modules.
//! - `dev_log!(Tag, Format, Args...)`: prints `[DEV:<TAG>] <message>` to stderr
//!   and mirrors it to the session file sink only when the `DevLog` Cargo
//!   feature is on (the build script emits it for the `debug` profile) and
//!   `IsEnabled::Fn(Tag)` holds; without the feature the macro expands to
//!   nothing, so a product build carries no dev logging at all.
//! - `MUST` under `Trace=short` alias the app-data prefix and suppress
//!   consecutive duplicate keys with a `(xN)` tail emitted on key change or
//!   `Dedup::FlushDedup::Fn`.
//! - `otel_span!` lives in `Diagnostics` (the standardized cfg-gated layer);
//!   `EmitOTLPSpan::Fn` remains the OTLP emission path it calls.
//!
//! ## Categories
//!
//! - `Support` groups the tag, timestamp and benign-error helpers: `DebugOnce`,
//!   `IsBenignEnoent`, `IsEnabled`, `IsShort`, `NowNano` and
//!   `SessionTimestamp`.
//! - `Output` groups the path, dedup and sink helpers: `Path`, `Dedup`
//!   (`any(feature = "DevLog", feature = "Telemetry")`), `EmitOTLPSpan`
//!   (`any(feature = "DevLog", feature = "Telemetry")`) and `Sink`.
//! - `MacroEnabled` and `MacroStub` stay declared at this root with their
//!   original `#[cfg]`, `#[path]` and `#[macro_use]` attributes so the
//!   `dev_log!` macro keeps its original textual scope and file resolution.
//!
//! `Support` and `Output` are public and re-exported at this root, so every
//! original path (`DevLog::<Child>`) remains valid.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each helper owns its own
//!   behaviour.
//! - Without the `DevLog` feature the macro body is absent (empty expansion);
//!   `SessionTimestamp`, `IsEnabled`, `IsShort`, `AliasPath`, `AppDataPrefix`,
//!   `DebugOnce`, `IsBenignEnoent` and `NowNano` stay declared for path
//!   derivation and diagnostics. The sink/eager/dedup/OTLP helpers
//!   (`DedupState`, `EmitOTLPSpan`, `FlushDedup`, `InitEager`) are gated on
//!   `any(feature = "DevLog", feature = "Telemetry")` so a product build
//!   carries no dev-log sink code at all.
//! Schema index: this file declares its children; the exported `dev_log!`
//! macro lives in `DevLog/Macro/Enabled.rs` or `DevLog/Macro/Stub.rs`.

pub mod Support;

pub mod Output;

#[cfg(feature = "DevLog")]
#[path = "DevLog/Macro/Enabled.rs"]
#[macro_use]
pub mod MacroEnabled;

#[cfg(not(feature = "DevLog"))]
#[path = "DevLog/Macro/Stub.rs"]
#[macro_use]
pub mod MacroStub;

pub use Support::*;

pub use Output::*;
