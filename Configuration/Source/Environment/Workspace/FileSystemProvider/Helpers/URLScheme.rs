//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Helpers::URLScheme: returns the non-`file` scheme of `URI`, or `None` for a local `file:` URI

/// Returns the non-`file` scheme of `URI`, or `None` for a local `file:` URI.
pub(crate) fn Fn(URI: &Url) -> Option<String> {
	match URI.scheme() {
		"file" => None,

		Scheme => Some(Scheme.to_string()),
	}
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
