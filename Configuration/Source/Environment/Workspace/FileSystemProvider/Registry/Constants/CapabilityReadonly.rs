//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Constants::CapabilityReadonly: `FileSystemProviderCapabilities.Readonly`: writes, creates, deletes and renames are refused by the provider

/// `FileSystemProviderCapabilities.Readonly`: writes, creates, deletes and
/// renames are refused by the provider.
pub const Const: u64 = 2048;

use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};

use crate::dev_log;
