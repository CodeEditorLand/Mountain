//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Helpers::RequireRegistration: looks up the registration for `Scheme` or refuses it with a typed error

/// Looks up the registration for `Scheme` or refuses it with a typed error.
pub(crate) fn Fn(
	Scheme: &str,

	ArgumentName: &str,
) -> Result<
	Registry::Types::Registration::TypesRegistration,
	Error_Common::ErrorCommon,
> {
	Registry::Lookup::Lookup::Fn(Scheme).ok_or_else(|| {
		Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: ArgumentName.to_string(),

			Reason: Registry::Lookup::UnsupportedSchemeMessage::Fn(Scheme),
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

use crate::Environment::{
	MountainEnvironment::MountainEnvironment,
	Workspace::FileSystemProvider::Registry,
};
