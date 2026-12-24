//! # LibraryMountain::ProcessManagement::InitializationData::Identity: session, machine and install identity
//!
//! ## Contract
//!
//! - Declares the process identity helpers: `SessionCache`/`SessionID`,
//!   `MachineCache`/`GetOrGenerateMachineID`, `FirstSessionDate`,
//!   `NewInstallMarker` and `IsNewAppInstallAt`.
//! - `MUST` keep one session ID and one cached machine ID across both payload
//!   builders.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one cache,
//!   constant or helper.

/// Process-lifetime session cache.
pub mod SessionCache;

/// Process-wide session ID reader.
pub mod SessionID;

/// Process-lifetime machine-id cache.
pub mod MachineCache;

/// Loads or generates the persistent machine ID.
pub mod GetOrGenerateMachineID;

/// Fixed `telemetryInfo.firstSessionDate` seed.
pub mod FirstSessionDate;

/// Builds the new-install storage marker path.
pub mod NewInstallMarker;

/// Reports whether the profile is still a new install.
pub mod IsNewAppInstallAt;
