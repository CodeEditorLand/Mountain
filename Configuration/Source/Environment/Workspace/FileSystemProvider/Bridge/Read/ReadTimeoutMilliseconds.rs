//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge::Read::ReadTimeoutMilliseconds: const

/// Timeout for read-only provider operations (stat, readdir, readFile).
pub(crate) const Const:u64 = 15_000;

use base64::{Engine as _, engine::general_purpose::STANDARD};

use serde_json::{Value, json};

use Common::FileSystem::DTO::{Stat, Type};

use crate::Environment::Workspace::FileSystemProvider::Registry::{
	self,
	Registration,
};
