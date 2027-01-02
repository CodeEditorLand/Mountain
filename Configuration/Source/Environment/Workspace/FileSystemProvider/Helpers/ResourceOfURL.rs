//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Helpers::ResourceOfURL: builds URI components for a provider-scheme `URL`

/// Builds URI components for a provider-scheme `URL`.
pub(crate) fn Fn(URI: &Url) -> Value {
	Registry::Components::Components::Fn(URI.as_str())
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

use crate::Environment::{
	MountainEnvironment::MountainEnvironment,
	Workspace::FileSystemProvider::Registry,
};
