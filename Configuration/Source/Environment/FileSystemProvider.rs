//! # LibraryMountain::Environment::FileSystemProvider: file system provider facade
//!
//! ## Contract
//!
//! - `FileSystem::Reader::Trait` and `Writer::Trait` for `MountainEnvironment`:
//!   the impls delegate `ReadFile`, `StatFile`, `ReadDirectory`, `WriteFile`,
//!   `CreateDirectory`, `Delete`, `Rename`, `Copy` and `CreateFile` to
//!   `ReadOperations`/`WriteOperations`, which enforce
//!   `Utility::PathSecurity::Fn` before disk access.
//! - `MUST` propagate path security and IO errors as `Error_Common::Enum`.
//!
//! ## Limits
//!
//! - Nothing at this level: each operation child enforces path security and
//!   performs the IO.
//!
//! Cohesive mechanism: the Reader::Trait and Writer::Trait impls delegate to
//! the operation modules; splitting the impls would separate one provider
//! surface.

use std::path::PathBuf;

use Common::{
	Error::Common as Error_Common,
	FileSystem::{
		DTO::{Stat, Type},
		Reader,
		Writer,
	},
};

use async_trait::async_trait;

use super::MountainEnvironment::MountainEnvironment;

/// File read, stat and directory listing operations.
mod ReadOperations;

/// File write, create, delete, rename and copy operations.
mod WriteOperations;

#[async_trait]
impl Reader::Trait for MountainEnvironment {

	/// Reads the full contents of a file at the given path.
	async fn ReadFile(
		&self,

		path:&PathBuf,
	) -> Result<Vec<u8>, Error_Common::Enum> {
		ReadOperations::ReadFileImpl(self, path).await
	}

	/// Returns metadata (size, modification time, type) for a file at the
	/// given path.
	async fn StatFile(
		&self,

		path:&PathBuf,
	) -> Result<Stat::Struct, Error_Common::Enum> {
		ReadOperations::StatFileImpl(self, path).await
	}

	/// Lists the entries (file names and types) in a directory at the given
	/// path.
	async fn ReadDirectory(
		&self,

		path:&PathBuf,
	) -> Result<Vec<(String, Type::Enum)>, Error_Common::Enum> {
		ReadOperations::ReadDirectoryImpl(self, path).await
	}
}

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
		WriteOperations::WriteFileImpl(self, path, content, create, overwrite)
			.await
	}

	/// Creates a directory at the given path, optionally creating parent
	/// directories.
	async fn CreateDirectory(
		&self,

		path:&PathBuf,

		recursive:bool,
	) -> Result<(), Error_Common::Enum> {
		WriteOperations::CreateDirectoryImpl(self, path, recursive).await
	}

	/// Deletes a file or directory, optionally recursive and using the
	/// system trash.
	async fn Delete(
		&self,

		path:&PathBuf,

		recursive:bool,

		use_trash:bool,
	) -> Result<(), Error_Common::Enum> {
		WriteOperations::DeleteImpl(self, path, recursive, use_trash).await
	}

	/// Renames (moves) a file or directory from source to target, optionally
	/// overwriting the target.
	async fn Rename(
		&self,

		source:&PathBuf,

		Target:&PathBuf,

		overwrite:bool,
	) -> Result<(), Error_Common::Enum> {
		WriteOperations::RenameImpl(self, source, Target, overwrite).await
	}

	/// Copies a file from source to target, optionally overwriting the
	/// target.
	async fn Copy(
		&self,

		source:&PathBuf,

		Target:&PathBuf,

		overwrite:bool,
	) -> Result<(), Error_Common::Enum> {
		WriteOperations::CopyImpl(self, source, Target, overwrite).await
	}

	/// Creates an empty file at the given path.
	async fn CreateFile(
		&self,

		path:&PathBuf,
	) -> Result<(), Error_Common::Enum> {
		WriteOperations::CreateFileImpl(self, path).await
	}
}
