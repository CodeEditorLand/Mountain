//! # LibraryMountain::FeatureAvailability: runtime feature availability and fallbacks
//!
//! ## Contract
//!
//! - Consumes the canonical generated `FeatureCore` manifest
//!   (`crate::Generated_FeatureCore`, written by `Maintain FeatureCore`) and
//!   the shared typed vocabulary `Common::Domain::FeatureAvailability`; holds
//!   no second capability or feature table of its own.
//! - Expands each compact generated `ProfileSnapshot` through the
//!   Maintain-owned `Generated_FeatureCore::Features(Profile)` resolver; the
//!   profile snapshot carries only feature indices plus capabilities/Cargo
//!   features.
//! - `Select::Fn()` picks the profile snapshot for the running binary: the
//!   generated `Current()` environment selector first (`LAND_PROFILE`,
//!   `LandProfile`, `Profile`), then a pure match of the compiled Cargo gates
//!   against every generated `PROFILES` row (a build launched without profile
//!   env still reports its actual profile).
//! - `Report::Build` resolves every enabled snapshot feature through
//!   `Common::Domain::FeatureAvailability::Resolve::Fn` using the generated
//!   `Compiled` gate map, appends registry-only features as disabled, carries
//!   the profile's capability values and records degraded/unavailable warnings.
//!   Reactor and non-reactor builds both report their real state: a compiled
//!   reactor gate reports `Reactor`, a missing reactor gate with a present
//!   non-reactor path reports `Degraded`, a declared non-reactor state stays as
//!   declared, and an enabled feature whose gate is not compiled reports
//!   `Unavailable`.
//! - `Fallback::Record` stores a bounded ledger of fallback/degradation notices
//!   and emits the structured OTel counter `mountain.feature.fallback` plus the
//!   span `mountain:feature:fallback` (gated by `Telemetry` and debug
//!   assertions like every `otel_span!` site).
//! - `Summary::Fn()` logs the one-line summary and every warning, and emits
//!   the `mountain:feature:availability` OTel event. It is deferred to the
//!   first `RunEvent::Ready` (`Binary::Main::Entry::Run::Fn`) so the report
//!   never delays the boot prelude or window build.
//! - `Current::Fn()` is the single process-wide report (lazy, immutable);
//!   DebugREPL `availability` (`capabilities` alias) renders it as JSON.
//!
//! ## Limits
//!
//! - Read-only observation: never alters dispatch, routing or feature
//!   selection. Telemetry emission is compiled out without `Telemetry` plus
//!   debug assertions; the in-memory report and DebugREPL form always work.
//! - The report is a snapshot of the generated manifest and compiled gates; it
//!   is not re-derived when the runtime environment changes after first access.
//! - Runtime dispatch fallbacks observed after boot are recorded through
//!   `Fallback::Observe`/`Fallback::Record` into the bounded ledger (capacity
//!   `Fallback::Capacity`), not back into `Current::Fn()`'s immutable report.

/// The runtime availability report built from the generated manifest.
pub mod Report;

/// Selection of the generated profile snapshot for the running build.
pub mod Select;

/// The single process-wide runtime report.
pub mod Current;

/// Structured fallback/degradation ledger and OTel counters/spans.
pub mod Fallback;

/// Post-ready availability summary and warnings.
pub mod Summary;

#[cfg(test)]
mod Test;
