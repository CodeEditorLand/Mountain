//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Helpers::CrossSchemeRefusal: leaf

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
/// Refuses a cross-scheme rename/copy with the two schemes named.
pub(in crate::Environment::Workspace::FileSystemProvider) fn Fn(
	Operation:&str,

	SourceScheme:&str,

	TargetScheme:&str,
) -> Error_Common::Enum {
	Error_Common::Enum::InvalidArgument {
		ArgumentName:"Target".to_string(),

		Reason:format!(
			"Cannot {} from scheme '{}' to scheme '{}': only same-scheme \
			 provider operations are bridged",
			Operation, SourceScheme, TargetScheme
		),
	}
}
