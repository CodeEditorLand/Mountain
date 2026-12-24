//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Constants::CapabilityFileFolderCopy: leaf

use std::collections::HashMap;
use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};
use crate::dev_log;
/// `FileSystemProviderCapabilities.FileFolderCopy`: the provider implements
/// `copy`.
pub const Const:u64 = 8;
