//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Helpers::CrossSchemeRefusal: refuses a cross-scheme rename/copy with the two schemes named

/// Refuses a cross-scheme rename/copy with the two schemes named.
pub(crate) fn Fn(
	Operation: &str,

	SourceScheme: &str,

	TargetScheme: &str,
) -> Error_Common::ErrorCommon {
	Error_Common::ErrorCommon::InvalidArgument {
		ArgumentName: "Target".to_string(),

		Reason: format!(
			"Cannot {} from scheme '{}' to scheme '{}': only same-scheme \
			 provider operations are bridged",
			Operation, SourceScheme, TargetScheme
		),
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
