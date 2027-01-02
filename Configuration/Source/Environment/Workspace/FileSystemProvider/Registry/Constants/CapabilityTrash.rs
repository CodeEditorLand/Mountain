//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Constants::CapabilityTrash: `FileSystemProviderCapabilities.Trash`: the provider supports `useTrash`

/// `FileSystemProviderCapabilities.Trash`: the provider supports `useTrash`.
pub const Const: u64 = 4096;

use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};

use crate::dev_log;
