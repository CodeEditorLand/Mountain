//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Constants::CapabilityFileFolderCopy: leaf

/// `FileSystemProviderCapabilities.FileFolderCopy`: the provider implements
/// `copy`.
pub const Const:u64 = 8;

use std::collections::HashMap;

use once_cell::sync::Lazy;

use parking_lot::RwLock;

use serde_json::{Value, json};

use crate::dev_log;
