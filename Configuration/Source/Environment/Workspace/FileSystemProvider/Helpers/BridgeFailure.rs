//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Helpers::BridgeFailure: leaf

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
/// Maps a bridge error string to a typed Common error.
pub(in crate::Environment::Workspace::FileSystemProvider) fn Fn(Reason:String) -> Error_Common::Enum {
	Error_Common::Enum::IPCError { Description:Reason }
}
