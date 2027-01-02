//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Contract::ImplFileSystemProvider: records the extension provider for `Scheme` in the registry

#[async_trait]
impl FileSystem::Provider::ContractProviderTrait for MountainEnvironment {
	/// Records the extension provider for `Scheme` in the registry.
	async fn RegisterFileSystemProvider(
		&self,

		Scheme: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,

		Options: Option<Value>,
	) -> Result<(), Error_Common::ErrorCommon> {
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
			Capabilities |=
				Registry::Constants::CapabilityPathCaseSensitive::Const;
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
			Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "Scheme".to_string(),

				Reason,
			}
		})
	}

	/// Removes the provider registered for `Scheme`; absent is a no-op.
	async fn UnregisterFileSystemProvider(
		&self,

		Scheme: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		let _ = Registry::Lookup::UnregisterByScheme::Fn(&Scheme);

		Ok(())
	}

	/// Reads the resource at `URI`, bridging non-`file` schemes.
	async fn ReadFile(
		&self,

		URI: Url,
	) -> Result<Vec<u8>, Error_Common::ErrorCommon> {
		if URI.scheme() == "file" {
			return ReadOperations::ReadFileImpl::Fn(
				self,
				&LocalPathOfURL(&URI)?,
			)
			.await;
		}

		Bridge::ReadFile::Fn(
			&RequireRegistration(URI.scheme(), "URI")?,
			ResourceOfURL(&URI),
		)
		.await
		.map_err(BridgeFailure)
	}

	/// Writes `Content` to `URI`, bridging non-`file` schemes.
	async fn WriteFile(
		&self,

		URI: Url,

		Content: Vec<u8>,

		Options: Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		if URI.scheme() == "file" {
			return WriteOperations::WriteFileImpl::Fn(
				self,
				&LocalPathOfURL(&URI)?,
				Content,
				true,
				true,
			)
			.await;
		}

		let Create =
			Options.get("create").and_then(Value::as_bool).unwrap_or(true);

		let Overwrite =
			Options.get("overwrite").and_then(Value::as_bool).unwrap_or(true);

		Bridge::WriteFile::Fn(
			&RequireRegistration(URI.scheme(), "URI")?,
			ResourceOfURL(&URI),
			Content,
			json!({ "create": Create, "overwrite": Overwrite }),
		)
		.await
		.map_err(BridgeFailure)
	}

	/// Returns metadata for `URI`, bridging non-`file` schemes.
	async fn Stat(
		&self,

		URI: Url,
	) -> Result<Stat::DTOStat, Error_Common::ErrorCommon> {
		if URI.scheme() == "file" {
			return ReadOperations::StatFileImpl::Fn(
				self,
				&LocalPathOfURL(&URI)?,
			)
			.await;
		}

		let Registration = RequireRegistration(URI.scheme(), "URI")?;

		let Reply = Bridge::Stat::Fn(&Registration, ResourceOfURL(&URI))
			.await
			.map_err(BridgeFailure)?;

		Bridge::StatFromIStat::Fn(&Reply).map_err(BridgeFailure)
	}

	/// Lists the entries of `URI` as `(Name, FileTypeBits)`.
	async fn ReadDirectory(
		&self,

		URI: Url,
	) -> Result<Vec<(String, u8)>, Error_Common::ErrorCommon> {
		if URI.scheme() == "file" {
			return Ok(ReadOperations::ReadDirectoryImpl::Fn(
				self,
				&LocalPathOfURL(&URI)?,
			)
			.await?
			.into_iter()
			.map(|(Name, Kind)| (Name, Kind as u8))
			.collect());
		}

		Bridge::ReadDirectory::Fn(
			&RequireRegistration(URI.scheme(), "URI")?,
			ResourceOfURL(&URI),
		)
		.await
		.map_err(BridgeFailure)
	}

	/// Creates the directory at `URI`, creating ancestors.
	async fn CreateDirectory(
		&self,

		URI: Url,
	) -> Result<(), Error_Common::ErrorCommon> {
		if URI.scheme() == "file" {
			return WriteOperations::CreateDirectoryImpl::Fn(
				self,
				&LocalPathOfURL(&URI)?,
				true,
			)
			.await;
		}

		Bridge::CreateDirectory::Fn(
			&RequireRegistration(URI.scheme(), "URI")?,
			ResourceOfURL(&URI),
			true,
		)
		.await
		.map_err(BridgeFailure)
	}

	/// Deletes `URI` with `Options` (`{recursive, useTrash}`).
	async fn Delete(
		&self,

		URI: Url,

		Options: Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		let Recursive =
			Options.get("recursive").and_then(Value::as_bool).unwrap_or(true);

		let UseTrash =
			Options.get("useTrash").and_then(Value::as_bool).unwrap_or(false);

		if URI.scheme() == "file" {
			return WriteOperations::DeleteImpl::Fn(
				self,
				&LocalPathOfURL(&URI)?,
				Recursive,
				UseTrash,
			)
			.await;
		}

		Bridge::Delete::Fn(
			&RequireRegistration(URI.scheme(), "URI")?,
			ResourceOfURL(&URI),
			json!({ "recursive": Recursive, "useTrash": UseTrash }),
		)
		.await
		.map_err(BridgeFailure)
	}

	/// Renames `Source` to `Target` with `Options` (`{overwrite}`).
	async fn Rename(
		&self,

		Source: Url,

		Target: Url,

		Options: Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		let Overwrite =
			Options.get("overwrite").and_then(Value::as_bool).unwrap_or(false);

		let Scheme = ResolveSchemePair(
			"rename",
			URLScheme(&Source),
			URLScheme(&Target),
		)?;

		match Scheme {
			None => {
				let SourcePath = LocalPathOfURL(&Source)?;

				let TargetPath = LocalPathOfURL(&Target)?;

				WriteOperations::RenameImpl::Fn(
					self,
					&SourcePath,
					&TargetPath,
					Overwrite,
				)
				.await
			},

			Some(Scheme) => {
				Bridge::Rename::Fn(
					&RequireRegistration(&Scheme, "Source")?,
					ResourceOfURL(&Source),
					ResourceOfURL(&Target),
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

		Source: Url,

		Target: Url,

		Options: Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		let Overwrite =
			Options.get("overwrite").and_then(Value::as_bool).unwrap_or(false);

		let Scheme =
			ResolveSchemePair("copy", URLScheme(&Source), URLScheme(&Target))?;

		match Scheme {
			None => {
				let SourcePath = LocalPathOfURL(&Source)?;

				let TargetPath = LocalPathOfURL(&Target)?;

				WriteOperations::CopyImpl::Fn(
					self,
					&SourcePath,
					&TargetPath,
					Overwrite,
				)
				.await
			},

			Some(Scheme) => {
				Bridge::Copy::Fn(
					&RequireRegistration(&Scheme, "Source")?,
					ResourceOfURL(&Source),
					ResourceOfURL(&Target),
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

use super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Bridge,
	Helpers::{
		BridgeFailure::Fn as BridgeFailure,
		LocalPathOfURL::Fn as LocalPathOfURL,
		RequireRegistration::Fn as RequireRegistration,
		ResolveSchemePair::Fn as ResolveSchemePair,
		ResourceOfURL::Fn as ResourceOfURL,
		URLScheme::Fn as URLScheme,
	},
	ReadOperations,
	Registry,
	WriteOperations,
};
