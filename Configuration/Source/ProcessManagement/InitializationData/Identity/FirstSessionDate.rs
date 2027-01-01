//! # LibraryMountain::ProcessManagement::InitializationData::Identity::FirstSessionDate: telemetry seed date
//!
//! ## Contract
//!
//! - `Const: &str`: the seeded `telemetryInfo.firstSessionDate` for the
//!   extension host (`2024-01-01T00:00:00.000Z`).
//! - Vanilla `extHost.api.impl.ts` computes the extension API
//!   `env.isNewAppInstall` from this value (install age under 24 hours; an
//!   unparsable date is `false`), so the fixed 2024-01-01 seed makes that API
//!   value `false`. It is distinct from `environment.isNewAppInstall`, which
//!   tracks the storage marker in `IsNewAppInstallAt::Fn`.
//!
//! ## Limits
//!
//! - A fixed constant; it never advances with the process clock.

/// The seeded `telemetryInfo.firstSessionDate` for the extension host.
///
/// Vanilla `extHost.api.impl.ts` computes the extension API
/// `env.isNewAppInstall` from this value (install age under 24 hours; an
/// unparsable date is `false`), so the fixed 2024-01-01 seed makes that API
/// value `false`. It is distinct from `environment.isNewAppInstall`, which
/// tracks the storage marker below.
pub const Const: &str = "2024-01-01T00:00:00.000Z";
