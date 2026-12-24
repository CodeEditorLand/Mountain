//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Helpers::UrlScheme: leaf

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
/// Returns the non-`file` scheme of `URI`, or `None` for a local `file:` URI.
pub(in crate::Environment::Workspace::FileSystemProvider) fn Fn(URI:&Url) -> Option<String> {
	match URI.scheme() {
		"file" => None,

		Scheme => Some(Scheme.to_string()),
	}
}
