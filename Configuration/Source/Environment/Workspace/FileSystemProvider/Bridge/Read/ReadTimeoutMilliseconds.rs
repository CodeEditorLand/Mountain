//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge::Read::ReadTimeoutMilliseconds: const

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use Common::FileSystem::DTO::{Stat, Type};
use crate::Environment::Workspace::FileSystemProvider::Registry::{self, Registration};

/// Timeout for read-only provider operations (stat, readdir, readFile).
pub(in super::super) const Const:u64 = 15_000;
