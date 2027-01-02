//! # LibraryMountain::ProcessManagement::Sidecar: shared Cocoon/Grove sidecar lifecycle client
//!
//! ## Contract
//!
//! - Declares the shared sidecar client pieces: `Kind` (name/tag/label), `Health_Tick`,
//!   `Stop_And_Log`, `Sweep_Stale` and `Release_Session_Scope`.
//! - Each product keeps only its launch descriptor and log/health policy; the supervisor
//!   owns restart scheduling and the worker owns respawn.
//!
//! ## Limits
//!
//! - Sidecar-specific shared behavior only; product launch descriptors remain in
//!   `CocoonManagement`/`GroveManagement`.

/// Sidecar identity, log tag, label and health poll interval.
pub mod Kind;

/// Family-independent Ready-tick health monitor loop.
pub mod Health_Tick;

/// Family-independent supervisor stop + 2 s settlement wait + shutdown logs.
pub mod Stop_And_Log;

/// Family-independent verified stale-owner sweep.
pub mod Sweep_Stale;

/// Family-independent extension-host session-scope release.
pub mod Release_Session_Scope;
