//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Helpers::ResourceOfPath: leaf

/// Builds URI components for a provider-scheme path.
pub(crate) fn Fn(Path:&PathBuf) -> Value {
	Registry::Components::Components::Fn(&Path.to_string_lossy())
}

use std::path::PathBuf;
use Common::{
	Error::Common as Error_Common,
	FileSystem::{
		self,
		DTO::{Stat, Type},
		Reader,
		Writer,
	},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use url::Url;
use crate::Environment::MountainEnvironment::MountainEnvironment;

use crate::Environment::Workspace::FileSystemProvider::Registry;
