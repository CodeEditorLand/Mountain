//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Helpers::RequireRegistration: leaf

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
/// Looks up the registration for `Scheme` or refuses it with a typed error.
pub(in crate::Environment::Workspace::FileSystemProvider) fn Fn(
	Scheme:&str,

	ArgumentName:&str,
) -> Result<Registry::Types::Registration::Struct, Error_Common::Enum> {
	Registry::Lookup::Lookup::Fn(Scheme).ok_or_else(|| {
		Error_Common::Enum::InvalidArgument {
			ArgumentName:ArgumentName.to_string(),

			Reason:Registry::Lookup::UnsupportedSchemeMessage::Fn(Scheme),
		}
	})
}
