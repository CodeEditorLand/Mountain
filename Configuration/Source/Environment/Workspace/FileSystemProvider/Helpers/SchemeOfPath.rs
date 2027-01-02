//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Helpers::SchemeOfPath: returns the non-`file` URI scheme embedded in `Path`, if any

/// Returns the non-`file` URI scheme embedded in `Path`, if any.
pub(crate) fn Fn(Path: &PathBuf) -> Option<String> {
	Registry::Lookup::SchemeOf::Fn(&Path.to_string_lossy())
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
