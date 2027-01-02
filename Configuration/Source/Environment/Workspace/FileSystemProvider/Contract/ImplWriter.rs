//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Contract::ImplWriter: writes content to a file, optionally creating or overwriting

#[async_trait]
impl Writer::ContractWriter for MountainEnvironment {
	/// Writes content to a file, optionally creating or overwriting it.
	async fn WriteFile(
		&self,

		path: &PathBuf,

		content: Vec<u8>,

		create: bool,

		overwrite: bool,
	) -> Result<(), Error_Common::ErrorCommon> {
		if let Some(Scheme) = SchemeOfPath(path) {
			return Bridge::WriteFile::Fn(
				&RequireRegistration(&Scheme, "Path")?,
				ResourceOfPath(path),
				content,
				json!({ "create": create, "overwrite": overwrite }),
			)
			.await
			.map_err(BridgeFailure);
		}

		WriteOperations::WriteFileImpl::Fn(
			self, path, content, create, overwrite,
		)
		.await
	}

	/// Creates a directory at the given path, optionally creating parent
	/// directories.
	async fn CreateDirectory(
		&self,

		path: &PathBuf,

		recursive: bool,
	) -> Result<(), Error_Common::ErrorCommon> {
		if let Some(Scheme) = SchemeOfPath(path) {
			return Bridge::CreateDirectory::Fn(
				&RequireRegistration(&Scheme, "Path")?,
				ResourceOfPath(path),
				recursive,
			)
			.await
			.map_err(BridgeFailure);
		}

		WriteOperations::CreateDirectoryImpl::Fn(self, path, recursive).await
	}

	/// Deletes a file or directory, optionally recursive and using the
	/// system trash.
	async fn Delete(
		&self,

		path: &PathBuf,

		recursive: bool,

		use_trash: bool,
	) -> Result<(), Error_Common::ErrorCommon> {
		if let Some(Scheme) = SchemeOfPath(path) {
			return Bridge::Delete::Fn(
				&RequireRegistration(&Scheme, "Path")?,
				ResourceOfPath(path),
				json!({ "recursive": recursive, "useTrash": use_trash }),
			)
			.await
			.map_err(BridgeFailure);
		}

		WriteOperations::DeleteImpl::Fn(self, path, recursive, use_trash).await
	}

	/// Renames (moves) a file or directory from source to target, optionally
	/// overwriting the target.
	async fn Rename(
		&self,

		source: &PathBuf,

		Target: &PathBuf,

		overwrite: bool,
	) -> Result<(), Error_Common::ErrorCommon> {
		let Scheme = ResolveSchemePair(
			"rename",
			SchemeOfPath(source),
			SchemeOfPath(Target),
		)?;

		match Scheme {
			None => {
				WriteOperations::RenameImpl::Fn(self, source, Target, overwrite)
					.await
			},

			Some(Scheme) => {
				Bridge::Rename::Fn(
					&RequireRegistration(&Scheme, "Source")?,
					ResourceOfPath(source),
					ResourceOfPath(Target),
					json!({ "overwrite": overwrite }),
				)
				.await
				.map_err(BridgeFailure)
			},
		}
	}

	/// Copies a file from source to target, optionally overwriting the
	/// target.
	async fn Copy(
		&self,

		source: &PathBuf,

		Target: &PathBuf,

		overwrite: bool,
	) -> Result<(), Error_Common::ErrorCommon> {
		let Scheme = ResolveSchemePair(
			"copy",
			SchemeOfPath(source),
			SchemeOfPath(Target),
		)?;

		match Scheme {
			None => {
				WriteOperations::CopyImpl::Fn(self, source, Target, overwrite)
					.await
			},

			Some(Scheme) => {
				Bridge::Copy::Fn(
					&RequireRegistration(&Scheme, "Source")?,
					ResourceOfPath(source),
					ResourceOfPath(Target),
					json!({ "overwrite": overwrite }),
				)
				.await
				.map_err(BridgeFailure)
			},
		}
	}

	/// Creates an empty file at the given path.
	async fn CreateFile(
		&self,

		path: &PathBuf,
	) -> Result<(), Error_Common::ErrorCommon> {
		// `CreateFileImpl` forwards a provider-scheme path through the bridge
		// and otherwise delegates to `WriteFileImpl`.
		WriteOperations::CreateFileImpl::Fn(self, path).await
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

use super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Bridge,
	Helpers::{
		BridgeFailure::Fn as BridgeFailure,
		RequireRegistration::Fn as RequireRegistration,
		ResolveSchemePair::Fn as ResolveSchemePair,
		ResourceOfPath::Fn as ResourceOfPath,
		SchemeOfPath::Fn as SchemeOfPath,
	},
	WriteOperations,
};
