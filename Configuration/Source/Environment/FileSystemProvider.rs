//! # LibraryMountain::Environment::FileSystemProvider: file system provider facade
//!
//! ## Contract
//!
//! - `FileSystem::Reader::Trait` and `Writer::Trait` for `MountainEnvironment`:
//!   the impls delegate `ReadFile`, `StatFile`, `ReadDirectory`, `WriteFile`,
//!   `CreateDirectory`, `Delete`, `Rename`, `Copy` and `CreateFile` to
//!   `ReadOperations`/`WriteOperations`, which enforce
//!   `Utility::PathSecurity::Fn` before disk access.
//! - `MUST` route a path whose text carries a non-`file` URI scheme through
//!   `Registry::Lookup` and `Bridge` to the extension host's
//!   `ExtHostFileSystem` proxy instead of local disk; `file:` and bare paths
//!   keep the local `ReadOperations`/`WriteOperations` path (mechanism:
//!   `Registry::SchemeOf` + `match`).
//! - `Common::FileSystem::Provider::Trait` for `MountainEnvironment`:
//!   `RegisterFileSystemProvider` stores scheme → handle/capabilities/options
//!   in `Registry`, `UnregisterFileSystemProvider` removes it, and the
//!   resource operations forward `Url`-addressed non-`file` resources through
//!   `Bridge` (`file:` resources delegate to the local operations).
//! - `MUST` refuse an unregistered non-`file` scheme with
//!   `Error_Common::Enum::InvalidArgument` naming the scheme, and a failed
//!   reverse call with `Error_Common::Enum::IPCError` carrying the bridge
//!   message (mechanism: `RequireRegistration` / `BridgeFailure`).
//! - `MUST` propagate path security and IO errors as `Error_Common::Enum`.
//!
//! ## Limits
//!
//! - A provider-scheme path is not checked by `Utility::PathSecurity::Fn`: the
//!   provider owns its path model, and the local security policy only covers
//!   local disk paths.
//! - Cross-scheme `Rename`/`Copy` (for example `memfs:` → `file:`) is refused
//!   with `InvalidArgument`; the provider bridge only forwards same-scheme
//!   operations.
//! - `CreateDirectory` on a provider scheme with `Recursive == true` walks the
//!   path segments with `fs.mkdir`/`fs.stat`; a provider with non-path
//!   addressing may create more requests than one call.
//! - The provider trait's `RegisterFileSystemProvider` accepts `Options` with
//!   `capabilities` (the ext-host bitmask) or the boolean
//!   `isReadonly`/`isCaseSensitive` flags; it does not validate that the
//!   capabilities match the provider implementation.
//!
//! Cohesive mechanism: the Reader/Writer impls and the provider trait impl
//! share the same scheme detection and bridge helpers; splitting them would
//! duplicate the forwarding rules.

use std::path::PathBuf;

use Common::{
	Error::Common as Error_Common,
	FileSystem::{
		self,
		DTO::{Stat, Type},
		Reader, Writer,
	},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use url::Url;

use super::MountainEnvironment::MountainEnvironment;

/// File read, stat and directory listing operations.
mod ReadOperations;

/// File write, create, delete, rename and copy operations.
mod WriteOperations;

/// Scheme → extension file-system provider registry.
pub mod Registry;

/// Reverse-bridge forwarding to the extension host `ExtHostFileSystem` proxy.
pub mod Bridge;

/// Returns the non-`file` URI scheme embedded in `Path`, if any.
fn SchemeOfPath(Path:&PathBuf) -> Option<String> {
	Registry::SchemeOf(&Path.to_string_lossy())
}

/// Looks up the registration for `Scheme` or refuses it with a typed error.
fn RequireRegistration(
	Scheme:&str,

	ArgumentName:&str,
) -> Result<Registry::Registration, Error_Common::Enum> {
	Registry::Lookup(Scheme).ok_or_else(|| {
		Error_Common::Enum::InvalidArgument {
			ArgumentName:ArgumentName.to_string(),

			Reason:Registry::UnsupportedSchemeMessage(Scheme),
		}
	})
}

/// Maps a bridge error string to a typed Common error.
fn BridgeFailure(Reason:String) -> Error_Common::Enum {
	Error_Common::Enum::IPCError { Description:Reason }
}

/// Builds URI components for a provider-scheme path.
fn ResourceOfPath(Path:&PathBuf) -> Value {
	Registry::Components(&Path.to_string_lossy())
}

/// Builds URI components for a provider-scheme `Url`.
fn ResourceOfUrl(URI:&Url) -> Value {
	Registry::Components(URI.as_str())
}

/// Maps a `Url` with the `file` scheme to a native path.
fn LocalPathOfUrl(URI:&Url) -> Result<PathBuf, Error_Common::Enum> {
	URI.to_file_path().map_err(|_| Error_Common::Enum::InvalidArgument {
		ArgumentName:"URI".to_string(),

		Reason:"Cannot convert file URI to a native path".to_string(),
	})
}

/// Refuses a cross-scheme rename/copy with the two schemes named.
fn CrossSchemeRefusal(
	Operation:&str,

	SourceScheme:&str,

	TargetScheme:&str,
) -> Error_Common::Enum {
	Error_Common::Enum::InvalidArgument {
		ArgumentName:"Target".to_string(),

		Reason:format!(
			"Cannot {} from scheme '{}' to scheme '{}': only same-scheme \
			 provider operations are bridged",
			Operation, SourceScheme, TargetScheme
		),
	}
}

#[async_trait]
impl Reader::Trait for MountainEnvironment {
	/// Reads the full contents of a file at the given path.
	async fn ReadFile(
		&self,

		path:&PathBuf,
	) -> Result<Vec<u8>, Error_Common::Enum> {
		if let Some(Scheme) = SchemeOfPath(path) {
			let Registration = RequireRegistration(&Scheme, "Path")?;

			return Bridge::ReadFile(&Registration, ResourceOfPath(path))
				.await
				.map_err(BridgeFailure);
		}

		ReadOperations::ReadFileImpl(self, path).await
	}

	/// Returns metadata (size, modification time, type) for a file at the
	/// given path.
	async fn StatFile(
		&self,

		path:&PathBuf,
	) -> Result<Stat::Struct, Error_Common::Enum> {
		if let Some(Scheme) = SchemeOfPath(path) {
			let Registration = RequireRegistration(&Scheme, "Path")?;

			let Reply = Bridge::Stat(&Registration, ResourceOfPath(path))
				.await
				.map_err(BridgeFailure)?;

			return Bridge::StatFromIStat(&Reply).map_err(BridgeFailure);
		}

		ReadOperations::StatFileImpl(self, path).await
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
				Bridge::ReadDirectory(&Registration, ResourceOfPath(path))
					.await
					.map_err(BridgeFailure)?;

			let mut Mapped:Vec<(String, Type::Enum)> = Entries
				.into_iter()
				.map(|(Name, Bits)| {
					(Name, Bridge::TypeFromBits(Bits))
				})
				.collect();

			Mapped.sort_by(|A, B| A.0.cmp(&B.0));

			return Ok(Mapped);
		}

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
		if let Some(Scheme) = SchemeOfPath(path) {
			let Registration = RequireRegistration(&Scheme, "Path")?;

			return Bridge::WriteFile(
				&Registration,
				ResourceOfPath(path),
				content,
				json!({ "create": create, "overwrite": overwrite }),
			)
			.await
			.map_err(BridgeFailure);
		}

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
		if let Some(Scheme) = SchemeOfPath(path) {
			let Registration = RequireRegistration(&Scheme, "Path")?;

			return Bridge::CreateDirectory(
				&Registration,
				ResourceOfPath(path),
				recursive,
			)
			.await
			.map_err(BridgeFailure);
		}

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
		if let Some(Scheme) = SchemeOfPath(path) {
			let Registration = RequireRegistration(&Scheme, "Path")?;

			return Bridge::Delete(
				&Registration,
				ResourceOfPath(path),
				json!({ "recursive": recursive, "useTrash": use_trash }),
			)
			.await
			.map_err(BridgeFailure);
		}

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
		let SourceScheme = SchemeOfPath(source);

		let TargetScheme = SchemeOfPath(Target);

		match (SourceScheme, TargetScheme) {
			(None, None) => {
				WriteOperations::RenameImpl(self, source, Target, overwrite)
					.await
			},

			(Some(SourceScheme), Some(TargetScheme))
				if SourceScheme == TargetScheme =>
			{
				let Registration =
					RequireRegistration(&SourceScheme, "Source")?;

				Bridge::Rename(
					&Registration,
					ResourceOfPath(source),
					ResourceOfPath(Target),
					json!({ "overwrite": overwrite }),
				)
				.await
				.map_err(BridgeFailure)
			},

			(Some(SourceScheme), Some(TargetScheme)) => Err(
				CrossSchemeRefusal("rename", &SourceScheme, &TargetScheme),
			),

			(Some(SourceScheme), None) => Err(CrossSchemeRefusal(
				"rename",
				&SourceScheme,
				"file",
			)),

			(None, Some(TargetScheme)) => Err(CrossSchemeRefusal(
				"rename",
				"file",
				&TargetScheme,
			)),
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
		let SourceScheme = SchemeOfPath(source);

		let TargetScheme = SchemeOfPath(Target);

		match (SourceScheme, TargetScheme) {
			(None, None) => {
				WriteOperations::CopyImpl(self, source, Target, overwrite)
					.await
			},

			(Some(SourceScheme), Some(TargetScheme))
				if SourceScheme == TargetScheme =>
			{
				let Registration =
					RequireRegistration(&SourceScheme, "Source")?;

				Bridge::Copy(
					&Registration,
					ResourceOfPath(source),
					ResourceOfPath(Target),
					json!({ "overwrite": overwrite }),
				)
				.await
				.map_err(BridgeFailure)
			},

			(Some(SourceScheme), Some(TargetScheme)) => Err(
				CrossSchemeRefusal("copy", &SourceScheme, &TargetScheme),
			),

			(Some(SourceScheme), None) => Err(CrossSchemeRefusal(
				"copy",
				&SourceScheme,
				"file",
			)),

			(None, Some(TargetScheme)) => Err(CrossSchemeRefusal(
				"copy",
				"file",
				&TargetScheme,
			)),
		}
	}

	/// Creates an empty file at the given path.
	async fn CreateFile(
		&self,

		path:&PathBuf,
	) -> Result<(), Error_Common::Enum> {
		// `CreateFileImpl` forwards a provider-scheme path through the bridge
		// and otherwise delegates to `WriteFileImpl`.
		WriteOperations::CreateFileImpl(self, path).await
	}
}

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
			.unwrap_or(Registry::CapabilityFileReadWrite);

		if OptionsValue
			.get("isReadonly")
			.and_then(Value::as_bool)
			.unwrap_or(false)
		{
			Capabilities |= Registry::CapabilityReadonly;
		}

		if OptionsValue
			.get("isCaseSensitive")
			.and_then(Value::as_bool)
			.unwrap_or(false)
		{
			Capabilities |= Registry::CapabilityPathCaseSensitive;
		}

		let ReadOnlyMessage = OptionsValue
			.get("readOnlyMessage")
			.or_else(|| OptionsValue.get("readonlyMessage"))
			.cloned();

		let ExtensionIdentifier = OptionsValue
			.get("extensionId")
			.or_else(|| OptionsValue.get("extension_id"))
			.cloned();

		Registry::RegisterWithExtension(
			&Scheme,
			u64::from(ProviderHandle),
			Capabilities,
			ReadOnlyMessage,
			&SideCarIdentifier,
			ExtensionIdentifier,
		)
		.map(|_| ())
		.map_err(|Reason| Error_Common::Enum::InvalidArgument {
			ArgumentName:"Scheme".to_string(),

			Reason,
		})
	}

	/// Removes the provider registered for `Scheme`; absent is a no-op.
	async fn UnregisterFileSystemProvider(
		&self,

		Scheme:String,
	) -> Result<(), Error_Common::Enum> {
		let _ = Registry::UnregisterByScheme(&Scheme);

		Ok(())
	}

	/// Reads the resource at `URI`, bridging non-`file` schemes.
	async fn ReadFile(&self, URI:Url) -> Result<Vec<u8>, Error_Common::Enum> {
		if URI.scheme() == "file" {
			let Path = LocalPathOfUrl(&URI)?;

			return ReadOperations::ReadFileImpl(self, &Path).await;
		}

		let Registration = RequireRegistration(URI.scheme(), "URI")?;

		Bridge::ReadFile(&Registration, ResourceOfUrl(&URI))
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

			return WriteOperations::WriteFileImpl(
				self, &Path, Content, true, true,
			)
			.await;
		}

		let Registration = RequireRegistration(URI.scheme(), "URI")?;

		let Create = Options
			.get("create")
			.and_then(Value::as_bool)
			.unwrap_or(true);

		let Overwrite = Options
			.get("overwrite")
			.and_then(Value::as_bool)
			.unwrap_or(true);

		Bridge::WriteFile(
			&Registration,
			ResourceOfUrl(&URI),
			Content,
			json!({ "create": Create, "overwrite": Overwrite }),
		)
		.await
		.map_err(BridgeFailure)
	}

	/// Returns metadata for `URI`, bridging non-`file` schemes.
	async fn Stat(
		&self,
		URI:Url,
	) -> Result<Stat::Struct, Error_Common::Enum> {
		if URI.scheme() == "file" {
			let Path = LocalPathOfUrl(&URI)?;

			return ReadOperations::StatFileImpl(self, &Path).await;
		}

		let Registration = RequireRegistration(URI.scheme(), "URI")?;

		let Reply = Bridge::Stat(&Registration, ResourceOfUrl(&URI))
			.await
			.map_err(BridgeFailure)?;

		Bridge::StatFromIStat(&Reply).map_err(BridgeFailure)
	}

	/// Lists the entries of `URI` as `(Name, FileTypeBits)`.
	async fn ReadDirectory(
		&self,

		URI:Url,
	) -> Result<Vec<(String, u8)>, Error_Common::Enum> {
		if URI.scheme() == "file" {
			let Path = LocalPathOfUrl(&URI)?;

			let Entries =
				ReadOperations::ReadDirectoryImpl(self, &Path).await?;

			return Ok(Entries
				.into_iter()
				.map(|(Name, Kind)| (Name, Kind as u8))
				.collect());
		}

		let Registration = RequireRegistration(URI.scheme(), "URI")?;

		Bridge::ReadDirectory(&Registration, ResourceOfUrl(&URI))
			.await
			.map_err(BridgeFailure)
	}

	/// Creates the directory at `URI`, creating ancestors.
	async fn CreateDirectory(
		&self,
		URI:Url,
	) -> Result<(), Error_Common::Enum> {
		if URI.scheme() == "file" {
			let Path = LocalPathOfUrl(&URI)?;

			return WriteOperations::CreateDirectoryImpl(self, &Path, true)
				.await;
		}

		let Registration = RequireRegistration(URI.scheme(), "URI")?;

		Bridge::CreateDirectory(&Registration, ResourceOfUrl(&URI), true)
			.await
			.map_err(BridgeFailure)
	}

	/// Deletes `URI` with `Options` (`{recursive, useTrash}`).
	async fn Delete(
		&self,

		URI:Url,

		Options:Value,
	) -> Result<(), Error_Common::Enum> {
		let Recursive = Options
			.get("recursive")
			.and_then(Value::as_bool)
			.unwrap_or(true);

		let UseTrash = Options
			.get("useTrash")
			.and_then(Value::as_bool)
			.unwrap_or(false);

		if URI.scheme() == "file" {
			let Path = LocalPathOfUrl(&URI)?;

			return WriteOperations::DeleteImpl(
				self, &Path, Recursive, UseTrash,
			)
			.await;
		}

		let Registration = RequireRegistration(URI.scheme(), "URI")?;

		Bridge::Delete(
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
		let Overwrite = Options
			.get("overwrite")
			.and_then(Value::as_bool)
			.unwrap_or(false);

		let SourceScheme = match Source.scheme() {
			"file" => None,

			Scheme => Some(Scheme.to_string()),
		};

		let TargetScheme = match Target.scheme() {
			"file" => None,

			Scheme => Some(Scheme.to_string()),
		};

		match (SourceScheme, TargetScheme) {
			(None, None) => {
				let SourcePath = LocalPathOfUrl(&Source)?;

				let TargetPath = LocalPathOfUrl(&Target)?;

				WriteOperations::RenameImpl(
					self, &SourcePath, &TargetPath, Overwrite,
				)
				.await
			},

			(Some(SourceScheme), Some(TargetScheme))
				if SourceScheme == TargetScheme =>
			{
				let Registration =
					RequireRegistration(&SourceScheme, "Source")?;

				Bridge::Rename(
					&Registration,
					ResourceOfUrl(&Source),
					ResourceOfUrl(&Target),
					json!({ "overwrite": Overwrite }),
				)
				.await
				.map_err(BridgeFailure)
			},

			(Some(SourceScheme), Some(TargetScheme)) => Err(
				CrossSchemeRefusal("rename", &SourceScheme, &TargetScheme),
			),

			(Some(SourceScheme), None) => Err(CrossSchemeRefusal(
				"rename",
				&SourceScheme,
				"file",
			)),

			(None, Some(TargetScheme)) => Err(CrossSchemeRefusal(
				"rename",
				"file",
				&TargetScheme,
			)),
		}
	}

	/// Copies `Source` to `Target` with `Options` (`{overwrite}`).
	async fn Copy(
		&self,

		Source:Url,

		Target:Url,

		Options:Value,
	) -> Result<(), Error_Common::Enum> {
		let Overwrite = Options
			.get("overwrite")
			.and_then(Value::as_bool)
			.unwrap_or(false);

		let SourceScheme = match Source.scheme() {
			"file" => None,

			Scheme => Some(Scheme.to_string()),
		};

		let TargetScheme = match Target.scheme() {
			"file" => None,

			Scheme => Some(Scheme.to_string()),
		};

		match (SourceScheme, TargetScheme) {
			(None, None) => {
				let SourcePath = LocalPathOfUrl(&Source)?;

				let TargetPath = LocalPathOfUrl(&Target)?;

				WriteOperations::CopyImpl(
					self, &SourcePath, &TargetPath, Overwrite,
				)
				.await
			},

			(Some(SourceScheme), Some(TargetScheme))
				if SourceScheme == TargetScheme =>
			{
				let Registration =
					RequireRegistration(&SourceScheme, "Source")?;

				Bridge::Copy(
					&Registration,
					ResourceOfUrl(&Source),
					ResourceOfUrl(&Target),
					json!({ "overwrite": Overwrite }),
				)
				.await
				.map_err(BridgeFailure)
			},

			(Some(SourceScheme), Some(TargetScheme)) => Err(
				CrossSchemeRefusal("copy", &SourceScheme, &TargetScheme),
			),

			(Some(SourceScheme), None) => Err(CrossSchemeRefusal(
				"copy",
				&SourceScheme,
				"file",
			)),

			(None, Some(TargetScheme)) => Err(CrossSchemeRefusal(
				"copy",
				"file",
				&TargetScheme,
			)),
		}
	}
}
