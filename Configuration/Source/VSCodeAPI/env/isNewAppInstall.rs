//! # VSCodeAPI::env::isNewAppInstall: the env.isNewAppInstall tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/env/isNewAppInstall`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/env/isNewAppInstall`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates Args as
//!   JSON and returns the constant new-install flag false because the seeded
//!   `telemetryInfo.firstSessionDate` is older than the 24-hour window. This
//!   mirrors vanilla `extHost.api.impl.ts`, which computes the extension API
//!   `env.isNewAppInstall` from `initData.telemetryInfo.firstSessionDate`
//!   (install age under 24 hours; an unparsable date is false), not from
//!   `initData.environment.isNewAppInstall`.
//! - `envisNewAppInstall` (`ImplSurface`) implements `Surface::Projection::Contract::Surface`
//!   under `Surface_Generated`: `Handle(Args)` delegates to
//!   `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not read live `telemetryInfo` or emit; the
//!   caller owns `RunTime.Environment` and performs the read.
//! - The init-data `firstSessionDate` is the fixed `FirstSessionDate` seed
//!   (2024-01-01T00:00:00.000Z), so the decision is deterministically false; a
//!   dynamic first-session date would require a live environment read.
//! - `InitData.environment.isNewAppInstall` is seeded dynamically from the
//!   global-storage marker
//!   (`InitializationData::Identity::IsNewAppInstallAt::Fn`), but the
//!   extension-host `env.isNewAppInstall` API this tile mirrors computes from
//!   `telemetryInfo.firstSessionDate`, which is the fixed 2024-01-01 seed. The
//!   two fields are intentionally distinct and do not share a policy helper.
//! - `Handle` and `envisNewAppInstall` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/ProcessManagement/InitializationData.rs:121
//! (`FirstSessionDate` seed) and
//! Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.
//! api.impl.ts:465 (vanilla API derivation).

/// `envisNewAppInstall` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct envisNewAppInstall;

#[path = "isNewAppInstall/Contract.rs"]
pub mod Contract;

#[path = "isNewAppInstall/Effect.rs"]
pub mod Effect;

#[path = "isNewAppInstall/ImplSurface.rs"]
pub mod ImplSurface;
