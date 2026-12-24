//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Contract::ImplWriter: leaf

#[async_trait]
impl Writer::Trait for MountainEnvironment {
	/// Writes content to a file, optionally creating or overwriting it.
	async fn WriteFile(
		&self,

		path:&PathBuf,

		content:Vec<u8>,

		create:bool,

		overwrite:bool,
	) -> Result<(), Error_Common::Enum> {
		if let Some(Scheme) = SchemeOfPath(path) {
			let Registration = RequireRegistration(&Scheme, "Path")?;

			return Bridge::WriteFile::Fn(
				&Registration,
				ResourceOfPath(path),
				content,
				json!({ "create": create, "overwrite": overwrite }),
			)
			.await
			.map_err(BridgeFailure);
		}

		WriteOperations::WriteFileImpl::Fn(self, path, content, create, overwrite)
			.await
	}

	/// Creates a directory at the given path, optionally creating parent
	/// directories.
	async fn CreateDirectory(
		&self,

		path:&PathBuf,

		recursive:bool,
	) -> Result<(), Error_Common::Enum> {
		if let Some(Scheme) = SchemeOfPath(path) {
			let Registration = RequireRegistration(&Scheme, "Path")?;

			return Bridge::CreateDirectory::Fn(
				&Registration,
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

		path:&PathBuf,

		recursive:bool,

		use_trash:bool,
	) -> Result<(), Error_Common::Enum> {
		if let Some(Scheme) = SchemeOfPath(path) {
			let Registration = RequireRegistration(&Scheme, "Path")?;

			return Bridge::Delete::Fn(
				&Registration,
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

		source:&PathBuf,

		Target:&PathBuf,

		overwrite:bool,
	) -> Result<(), Error_Common::Enum> {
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
				let Registration = RequireRegistration(&Scheme, "Source")?;

				Bridge::Rename::Fn(
					&Registration,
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

		source:&PathBuf,

		Target:&PathBuf,

		overwrite:bool,
	) -> Result<(), Error_Common::Enum> {
		let Scheme = ResolveSchemePair(
			"copy",
			SchemeOfPath(source),
			SchemeOfPath(Target),
		)?;

		match Scheme {
			None => {
				WriteOperations::CopyImpl::Fn(self, source, Target, overwrite).await
			},

			Some(Scheme) => {
				let Registration = RequireRegistration(&Scheme, "Source")?;

				Bridge::Copy::Fn(
					&Registration,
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

		path:&PathBuf,
	) -> Result<(), Error_Common::Enum> {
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
use super::super::super::super::MountainEnvironment::MountainEnvironment;

use super::super::Helpers::SchemeOfPath::Fn as SchemeOfPath;
use super::super::Helpers::RequireRegistration::Fn as RequireRegistration;
use super::super::Helpers::BridgeFailure::Fn as BridgeFailure;
use super::super::Helpers::ResourceOfPath::Fn as ResourceOfPath;
use super::super::Helpers::ResolveSchemePair::Fn as ResolveSchemePair;
use super::super::WriteOperations;
use super::super::Bridge;
