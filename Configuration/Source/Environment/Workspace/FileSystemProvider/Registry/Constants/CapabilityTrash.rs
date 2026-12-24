//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Constants::CapabilityTrash: leaf

use std::collections::HashMap;
use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};
use crate::dev_log;
/// `FileSystemProviderCapabilities.Trash`: the provider supports `useTrash`.
pub const Const:u64 = 4096;
