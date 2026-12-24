//! # LibraryMountain::ProcessManagement::InitializationData::Identity::SessionCache: process session cache
//!
//! ## Contract
//!
//! - `Const`: stable session ID for the lifetime of this process. Generated
//!   once on first access and reused by every call to
//!   `Sandbox::ConstructSandboxConfiguration::Fn` and
//!   `ExtensionHost::ConstructExtensionHostInitializationData::Fn` so
//!   extensions comparing `telemetryInfo.sessionID` across calls see the same
//!   value.
//!
//! ## Limits
//!
//! - In-memory only; generated on first access.

use std::sync::OnceLock;

/// Stable session ID for the lifetime of this process. Generated once on
/// first access and reused by every call to `ConstructSandboxConfiguration`
/// and `ConstructExtensionHostInitializationData` so extensions comparing
/// `telemetryInfo.sessionID` across calls see the same value.
pub(in super::super) static Const:OnceLock<String> = OnceLock::new();
