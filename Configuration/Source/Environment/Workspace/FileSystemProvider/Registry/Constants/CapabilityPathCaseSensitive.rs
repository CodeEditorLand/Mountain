//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Constants::CapabilityPathCaseSensitive: `FileSystemProviderCapabilities.PathCaseSensitive`: the provider compares paths case-sensitively

/// `FileSystemProviderCapabilities.PathCaseSensitive`: the provider compares
/// paths case-sensitively.
pub const Const: u64 = 1024;

use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};

use crate::dev_log;
