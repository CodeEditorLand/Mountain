//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Constants::CapabilityFileReadWrite: `FileSystemProviderCapabilities.FileReadWrite` (bit 1): the provider serves ordinary whole-file reads and writes

/// `FileSystemProviderCapabilities.FileReadWrite` (bit 1): the provider serves
/// ordinary whole-file reads and writes.
pub const Const: u64 = 2;

use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};

use crate::dev_log;
