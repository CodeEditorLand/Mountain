//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Helpers::BridgeFailure: maps a bridge error string to a typed Common error

/// Maps a bridge error string to a typed Common error.
pub(crate) fn Fn(Reason: String) -> Error_Common::ErrorCommon {
	Error_Common::ErrorCommon::IPCError { Description: Reason }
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
