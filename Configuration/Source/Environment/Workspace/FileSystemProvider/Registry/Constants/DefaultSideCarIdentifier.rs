//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Constants::DefaultSideCarIdentifier: the sidecar that hosts the vanilla extension host by default

/// The sidecar that hosts the vanilla extension host by default.
pub const Const: &str = "cocoon-main";

use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};

use crate::dev_log;
