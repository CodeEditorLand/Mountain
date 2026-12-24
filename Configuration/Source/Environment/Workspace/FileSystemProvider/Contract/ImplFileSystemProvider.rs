//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Contract::ImplFileSystemProvider: leaf

#[async_trait]
impl FileSystem::Provider::Trait for MountainEnvironment {
	/// Records the extension provider for `Scheme` in the registry.
	async fn RegisterFileSystemProvider(
		&self,

		Scheme:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,

		Options:Option<Value>,
	) -> Result<(), Error_Common::Enum> {
		let OptionsValue = Options.unwrap_or(Value::Null);

		let mut Capabilities = OptionsValue
			.get("capabilities")
			.and_then(Value::as_u64)
			.unwrap_or(Registry::Constants::CapabilityFileReadWrite::Const);

		if OptionsValue
			.get("isReadonly")
			.and_then(Value::as_bool)
			.unwrap_or(false)
		{
			Capabilities |= Registry::Constants::CapabilityReadonly::Const;
		}

		if OptionsValue
			.get("isCaseSensitive")
			.and_then(Value::as_bool)
			.unwrap_or(false)
		{
			Capabilities |= Registry::Constants::CapabilityPathCaseSensitive::Const;
		}

		let ReadOnlyMessage = OptionsValue
			.get("readOnlyMessage")
			.or_else(|| OptionsValue.get("readonlyMessage"))
			.cloned();

		let ExtensionIdentifier = OptionsValue
			.get("extensionId")
			.or_else(|| OptionsValue.get("extension_id"))
			.cloned();

		Registry::Lookup::RegisterWithExtension::Fn(
			&Scheme,
			u64::from(ProviderHandle),
			Capabilities,
			ReadOnlyMessage,
			&SideCarIdentifier,
			ExtensionIdentifier,
		)
		.map(|_| ())
		.map_err(|Reason| {
			Error_Common::Enum::InvalidArgument {
				ArgumentName:"Scheme".to_string(),

				Reason,
			}
		})
	}

	/// Removes the provider registered for `Scheme`; absent is a no-op.
	async fn UnregisterFileSystemProvider(
		&self,

		Scheme:String,
	) -> Result<(), Error_Common::Enum> {
		let _ = Registry::Lookup::UnregisterByScheme::Fn(&Scheme);

		Ok(())
	}

	/// Reads the resource at `URI`, bridging non-`file` schemes.
	async fn ReadFile(&self, URI:Url) -> Result<Vec<u8>, Error_Common::Enum> {
		if URI.scheme() == "file" {
			let Path = LocalPathOfUrl(&URI)?;

			return ReadOperations::ReadFileImpl::Fn(self, &Path).await;
		}

		let Registration = RequireRegistration(URI.scheme(), "URI")?;

		Bridge::ReadFile::Fn(&Registration, ResourceOfUrl(&URI))
			.await
			.map_err(BridgeFailure)
	}

	/// Writes `Content` to `URI`, bridging non-`file` schemes.
	async fn WriteFile(
		&self,

		URI:Url,

		Content:Vec<u8>,

		Options:Value,
	) -> Result<(), Error_Common::Enum> {
		if URI.scheme() == "file" {
			let Path = LocalPathOfUrl(&URI)?;

			return WriteOperations::WriteFileImpl::Fn(
				self, &Path, Content, true, true,
			)
			.await;
		}

		let Registration = RequireRegistration(URI.scheme(), "URI")?;

		let Create =
			Options.get("create").and_then(Value::as_bool).unwrap_or(true);

		let Overwrite =
			Options.get("overwrite").and_then(Value::as_bool).unwrap_or(true);

		Bridge::WriteFile::Fn(
			&Registration,
			ResourceOfUrl(&URI),
			Content,
			json!({ "create": Create, "overwrite": Overwrite }),
		)
		.await
		.map_err(BridgeFailure)
	}

	/// Returns metadata for `URI`, bridging non-`file` schemes.
	async fn Stat(&self, URI:Url) -> Result<Stat::Struct, Error_Common::Enum> {
		if URI.scheme() == "file" {
			let Path = LocalPathOfUrl(&URI)?;

			return ReadOperations::StatFileImpl::Fn(self, &Path).await;
		}

		let Registration = RequireRegistration(URI.scheme(), "URI")?;

		let Reply = Bridge::Stat::Fn(&Registration, ResourceOfUrl(&URI))
			.await
			.map_err(BridgeFailure)?;

		Bridge::StatFromIStat::Fn(&Reply).map_err(BridgeFailure)
	}

	/// Lists the entries of `URI` as `(Name, FileTypeBits)`.
	async fn ReadDirectory(
		&self,

		URI:Url,
	) -> Result<Vec<(String, u8)>, Error_Common::Enum> {
		if URI.scheme() == "file" {
			let Path = LocalPathOfUrl(&URI)?;

			let Entries =
				ReadOperations::ReadDirectoryImpl::Fn(self, &Path).await?;

			return Ok(Entries
				.into_iter()
				.map(|(Name, Kind)| (Name, Kind as u8))
				.collect());
		}

		let Registration = RequireRegistration(URI.scheme(), "URI")?;

		Bridge::ReadDirectory::Fn(&Registration, ResourceOfUrl(&URI))
			.await
			.map_err(BridgeFailure)
	}

	/// Creates the directory at `URI`, creating ancestors.
	async fn CreateDirectory(&self, URI:Url) -> Result<(), Error_Common::Enum> {
		if URI.scheme() == "file" {
			let Path = LocalPathOfUrl(&URI)?;

			return WriteOperations::CreateDirectoryImpl::Fn(self, &Path, true)
				.await;
		}

		let Registration = RequireRegistration(URI.scheme(), "URI")?;

		Bridge::CreateDirectory::Fn(&Registration, ResourceOfUrl(&URI), true)
			.await
			.map_err(BridgeFailure)
	}

	/// Deletes `URI` with `Options` (`{recursive, useTrash}`).
	async fn Delete(
		&self,

		URI:Url,

		Options:Value,
	) -> Result<(), Error_Common::Enum> {
		let Recursive =
			Options.get("recursive").and_then(Value::as_bool).unwrap_or(true);

		let UseTrash =
			Options.get("useTrash").and_then(Value::as_bool).unwrap_or(false);

		if URI.scheme() == "file" {
			let Path = LocalPathOfUrl(&URI)?;

			return WriteOperations::DeleteImpl::Fn(
				self, &Path, Recursive, UseTrash,
			)
			.await;
		}

		let Registration = RequireRegistration(URI.scheme(), "URI")?;

		Bridge::Delete::Fn(
			&Registration,
			ResourceOfUrl(&URI),
			json!({ "recursive": Recursive, "useTrash": UseTrash }),
		)
		.await
		.map_err(BridgeFailure)
	}

	/// Renames `Source` to `Target` with `Options` (`{overwrite}`).
	async fn Rename(
		&self,

		Source:Url,

		Target:Url,

		Options:Value,
	) -> Result<(), Error_Common::Enum> {
		let Overwrite =
			Options.get("overwrite").and_then(Value::as_bool).unwrap_or(false);

		let Scheme = ResolveSchemePair(
			"rename",
			UrlScheme(&Source),
			UrlScheme(&Target),
		)?;

		match Scheme {
			None => {
				let SourcePath = LocalPathOfUrl(&Source)?;

				let TargetPath = LocalPathOfUrl(&Target)?;

				WriteOperations::RenameImpl::Fn(
					self,
					&SourcePath,
					&TargetPath,
					Overwrite,
				)
				.await
			},

			Some(Scheme) => {
				let Registration = RequireRegistration(&Scheme, "Source")?;

				Bridge::Rename::Fn(
					&Registration,
					ResourceOfUrl(&Source),
					ResourceOfUrl(&Target),
					json!({ "overwrite": Overwrite }),
				)
				.await
				.map_err(BridgeFailure)
			},
		}
	}

	/// Copies `Source` to `Target` with `Options` (`{overwrite}`).
	async fn Copy(
		&self,

		Source:Url,

		Target:Url,

		Options:Value,
	) -> Result<(), Error_Common::Enum> {
		let Overwrite =
			Options.get("overwrite").and_then(Value::as_bool).unwrap_or(false);

		let Scheme =
			ResolveSchemePair("copy", UrlScheme(&Source), UrlScheme(&Target))?;

		match Scheme {
			None => {
				let SourcePath = LocalPathOfUrl(&Source)?;

				let TargetPath = LocalPathOfUrl(&Target)?;

				WriteOperations::CopyImpl::Fn(
					self,
					&SourcePath,
					&TargetPath,
					Overwrite,
				)
				.await
			},

			Some(Scheme) => {
				let Registration = RequireRegistration(&Scheme, "Source")?;

				Bridge::Copy::Fn(
					&Registration,
					ResourceOfUrl(&Source),
					ResourceOfUrl(&Target),
					json!({ "overwrite": Overwrite }),
				)
				.await
				.map_err(BridgeFailure)
			},
		}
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

use super::super::Helpers::RequireRegistration::Fn as RequireRegistration;
use super::super::Helpers::BridgeFailure::Fn as BridgeFailure;
use super::super::Helpers::ResourceOfUrl::Fn as ResourceOfUrl;
use super::super::Helpers::LocalPathOfUrl::Fn as LocalPathOfUrl;
use super::super::Helpers::UrlScheme::Fn as UrlScheme;
use super::super::Helpers::ResolveSchemePair::Fn as ResolveSchemePair;
use super::super::ReadOperations;
use super::super::WriteOperations;
use super::super::Registry;
use super::super::Bridge;
