//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Helpers::ResourceOfUrl: leaf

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
/// Builds URI components for a provider-scheme `Url`.
pub(in crate::Environment::Workspace::FileSystemProvider) fn Fn(URI:&Url) -> Value { Registry::Components::Components::Fn(URI.as_str()) }
