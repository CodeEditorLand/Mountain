//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Helpers::LocalPathOfURL: maps a `URL` with the `file` scheme to a native path

/// Maps a `URL` with the `file` scheme to a native path.
pub(crate) fn Fn(URI: &Url) -> Result<PathBuf, Error_Common::ErrorCommon> {
	URI.to_file_path().map_err(|_| {
		Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "URI".to_string(),

			Reason: "Cannot convert file URI to a native path".to_string(),
		}
	})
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
