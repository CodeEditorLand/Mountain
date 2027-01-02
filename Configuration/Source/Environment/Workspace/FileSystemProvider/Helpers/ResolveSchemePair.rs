//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Helpers::ResolveSchemePair: resolves a rename/copy scheme pair: `Ok(None)` for two local paths, `Ok(Some(scheme))` for matching non-`file` schemes, else refusal

/// Resolves a rename/copy scheme pair: `Ok(None)` for two local (`file`) paths,
/// `Ok(Some(scheme))` for two matching non-`file` schemes, and the
/// cross-scheme refusal otherwise. Shared by the path and `URL` rename/copy
/// implementations so both enforce the same same-scheme rule.
pub(crate) fn Fn(
	Operation: &str,

	SourceScheme: Option<String>,

	TargetScheme: Option<String>,
) -> Result<Option<String>, Error_Common::ErrorCommon> {
	match (SourceScheme, TargetScheme) {
		(None, None) => Ok(None),

		(Some(SourceScheme), Some(TargetScheme))
			if SourceScheme == TargetScheme =>
		{
			Ok(Some(SourceScheme))
		},

		(Some(SourceScheme), Some(TargetScheme)) => {
			Err(CrossSchemeRefusal(Operation, &SourceScheme, &TargetScheme))
		},

		(Some(SourceScheme), None) => {
			Err(CrossSchemeRefusal(Operation, &SourceScheme, "file"))
		},

		(None, Some(TargetScheme)) => {
			Err(CrossSchemeRefusal(Operation, "file", &TargetScheme))
		},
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
use super::CrossSchemeRefusal::Fn as CrossSchemeRefusal;
