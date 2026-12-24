//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Contract::ImplReader: leaf

#[async_trait]
impl Reader::Trait for MountainEnvironment {
	/// Reads the full contents of a file at the given path.
	async fn ReadFile(
		&self,

		path:&PathBuf,
	) -> Result<Vec<u8>, Error_Common::Enum> {
		if let Some(Scheme) = SchemeOfPath(path) {
			let Registration = RequireRegistration(&Scheme, "Path")?;

			return Bridge::ReadFile::Fn(&Registration, ResourceOfPath(path))
				.await
				.map_err(BridgeFailure);
		}

		ReadOperations::ReadFileImpl::Fn(self, path).await
	}

	/// Returns metadata (size, modification time, type) for a file at the
	/// given path.
	async fn StatFile(
		&self,

		path:&PathBuf,
	) -> Result<Stat::Struct, Error_Common::Enum> {
		if let Some(Scheme) = SchemeOfPath(path) {
			let Registration = RequireRegistration(&Scheme, "Path")?;

			let Reply = Bridge::Stat::Fn(&Registration, ResourceOfPath(path))
				.await
				.map_err(BridgeFailure)?;

			return Bridge::StatFromIStat::Fn(&Reply).map_err(BridgeFailure);
		}

		ReadOperations::StatFileImpl::Fn(self, path).await
	}

	/// Lists the entries (file names and types) in a directory at the given
	/// path.
	async fn ReadDirectory(
		&self,

		path:&PathBuf,
	) -> Result<Vec<(String, Type::Enum)>, Error_Common::Enum> {
		if let Some(Scheme) = SchemeOfPath(path) {
			let Registration = RequireRegistration(&Scheme, "Path")?;

			let Entries =
				Bridge::ReadDirectory::Fn(&Registration, ResourceOfPath(path))
					.await
					.map_err(BridgeFailure)?;

			let mut Mapped:Vec<(String, Type::Enum)> = Entries
				.into_iter()
				.map(|(Name, Bits)| (Name, Bridge::TypeFromBits::Fn(Bits)))
				.collect();

			Mapped.sort_by(|A, B| A.0.cmp(&B.0));

			return Ok(Mapped);
		}

		ReadOperations::ReadDirectoryImpl::Fn(self, path).await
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
use super::super::ReadOperations;
use super::super::Bridge;
