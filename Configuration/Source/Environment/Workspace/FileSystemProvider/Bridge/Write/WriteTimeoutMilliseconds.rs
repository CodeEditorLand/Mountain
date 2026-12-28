//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge::Write::WriteTimeoutMilliseconds: const

/// Timeout for mutating provider operations (writeFile, mkdir, delete, rename,
/// copy).
pub(crate) const Const:u64 = 30_000;

use base64::{Engine as _, engine::general_purpose::STANDARD};

use serde_json::{Value, json};

use Common::FileSystem::DTO::{Stat, Type};

use super::super::super::Registry::{self, Registration};
