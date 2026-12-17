//! # Mountain::Environment::FileSystemProvider
//!
//! ## What this is
//!
//! `FileSystem::Reader::Trait` and `Writer::Trait` for `MountainEnvironment`:
//! the impl blocks delegate `ReadFile`, `StatFile`, `ReadDirectory`,
//! `WriteFile`, `CreateDirectory`, `Delete`, `Rename`, `Copy` and `CreateFile`
//! to the private `ReadOperations`/`WriteOperations` submodules, which enforce
//! `Utility::PathSecurity::IsPathAllowedForAccess` before touching the disk.
//!
//! ## What it refuses
//!
//! - Nothing at this level: path security and IO errors propagate as
//!   `Common::Enum`.
//! Schema index: this file declares its children and holds no definition of its
//! own.

use std::path::PathBuf;

use CommonLibrary::{
	Error::Common,
	FileSystem::{
		DTO::{Stat, Type},
		Reader,
		Writer,
	},
};
use async_trait::async_trait;

use super::MountainEnvironment::MountainEnvironment;

// Private submodules containing the actual implementation
mod ReadOperations;

mod WriteOperations;

#[async_trait]
impl Reader::Trait for MountainEnvironment {
	/// Reads the full contents of a file at the given path.
	async fn ReadFile(&self, path:&PathBuf) -> Result<Vec<u8>, Common::Enum> {
		ReadOperations::read_file_impl(self, path).await
	}

	/// Returns metadata (size, modification time, type) for a file at the
	/// given path.
	async fn StatFile(
		&self,

		path:&PathBuf,
	) -> Result<Stat::Struct, Common::Enum> {
		ReadOperations::stat_file_impl(self, path).await
	}

	/// Lists the entries (file names and types) in a directory at the given
	/// path.
	async fn ReadDirectory(
		&self,

		path:&PathBuf,
	) -> Result<Vec<(String, Type::Enum)>, Common::Enum> {
		ReadOperations::read_directory_impl(self, path).await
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
	) -> Result<(), Common::Enum> {
		WriteOperations::write_file_impl(self, path, content, create, overwrite)
			.await
	}

	/// Creates a directory at the given path, optionally creating parent
	/// directories.
	async fn CreateDirectory(
		&self,

		path:&PathBuf,

		recursive:bool,
	) -> Result<(), Common::Enum> {
		WriteOperations::create_directory_impl(self, path, recursive).await
	}

	/// Deletes a file or directory, optionally recursive and using the
	/// system trash.
	async fn Delete(
		&self,

		path:&PathBuf,

		recursive:bool,

		use_trash:bool,
	) -> Result<(), Common::Enum> {
		WriteOperations::delete_impl(self, path, recursive, use_trash).await
	}

	/// Renames (moves) a file or directory from source to target, optionally
	/// overwriting the target.
	async fn Rename(
		&self,

		source:&PathBuf,

		target:&PathBuf,

		overwrite:bool,
	) -> Result<(), Common::Enum> {
		WriteOperations::rename_impl(self, source, target, overwrite).await
	}

	/// Copies a file from source to target, optionally overwriting the
	/// target.
	async fn Copy(
		&self,

		source:&PathBuf,

		target:&PathBuf,

		overwrite:bool,
	) -> Result<(), Common::Enum> {
		WriteOperations::copy_impl(self, source, target, overwrite).await
	}

	/// Creates an empty file at the given path.
	async fn CreateFile(&self, path:&PathBuf) -> Result<(), Common::Enum> {
		WriteOperations::create_file_impl(self, path).await
	}
}
