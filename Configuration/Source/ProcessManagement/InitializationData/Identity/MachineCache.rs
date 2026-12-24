//! # LibraryMountain::ProcessManagement::InitializationData::Identity::MachineCache: persistent machine-id cache
//!
//! ## Contract
//!
//! - `Const`: process-lifetime cache for the persistent machine ID. Both
//!   `Sandbox::ConstructSandboxConfiguration::Fn` and
//!   `ExtensionHost::ConstructExtensionHostInitializationData::Fn` need the ID;
//!   without the cache the machine-id file is read from disk twice per boot.
//!
//! ## Limits
//!
//! - In-memory only; the disk write is best-effort in
//!   `GetOrGenerateMachineID::Fn`.

use std::sync::OnceLock;

/// Process-lifetime cache for the persistent machine ID. Both
/// `ConstructSandboxConfiguration` and
/// `ConstructExtensionHostInitializationData` need the ID; without the
/// cache the machine-id file is read from disk twice per boot.
pub(in super::super) static Const:OnceLock<String> = OnceLock::new();
