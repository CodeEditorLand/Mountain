//! # LibraryMountain::Environment::FileSystemProvider::WriteOperations: write ops
//!
//! ## Contract
//!
//! - `WriteFileImpl(<Environment>, <Path>, <Content>, <Create>, <Overwrite>) ->
//!   Result<(), Error_Common::Enum>`: validates size (1 GB cap), enforces
//!   create/overwrite semantics, creates missing parent directories and writes
//!   bytes through a sibling temporary file renamed over the target.
//! - `CreateDirectoryImpl`, `DeleteImpl` (recursive or not; `use_trash` moves
//!   the path to the OS trash via `NativeHost::MoveItemToTrash`, falling back
//!   to direct deletion when the trash command is unavailable), `RenameImpl`,
//!   `CopyImpl` (iterative directory copy, self-copy refused) and
//!   `CreateFileImpl` perform their named operations.
//! - `CreateFileImpl` forwards a path whose text carries a non-`file` URI
//!   scheme to the extension-host provider through `Bridge::WriteFile` with
//!   `{create: true, overwrite: false}` (mechanism: `Registry::SchemeOf`); the
//!   Reader/Writer trait impls perform the same check for the other operations
//!   before calling the local implementations.
//! - `MUST` run `Utility::PathSecurity::Fn` on every path before disk access.
//! - Refuses disallowed paths (mechanism: `Result` from path security), content
//!   over 1 GB and a file parent for a directory (mechanism: `Result` returning
//!   `InvalidArgument`), an existing target without `overwrite` (mechanism:
//!   `Result` returning `FileSystemFileExists`) and a missing source
//!   (mechanism: `Result` returning `FileSystemNotFound`); deleting a missing
//!   path returns `Ok(())`.
//!
//! ## Limits
//!
//! - `DeleteImpl` moves to the OS trash only when `use_trash` is true and the
//!   host trash command succeeds (macOS Finder, Linux `gio trash`/`trash`,
//!   Windows PowerShell shell namespace); otherwise it deletes directly and
//!   logs the fallback. The trash path does not distinguish recursive from
//!   non-recursive deletes.
//! - `WriteFileImpl` stages in a sibling `.<name>.tmp-<pid>-<n>` file and
//!   renames it over the target, so a failed write leaves the previous target
//!   intact. The temporary file is removed on a failed write or rename; a crash
//!   between write and rename can still leave it behind.
//! - `CopyImpl` dereferences symlinks during directory copies.
//! - These functions only serve local disk paths: a non-`file` URI scheme is
//!   intercepted by the `Writer` trait impl (or `CreateFileImpl`) in the parent
//!   module and forwarded through the bridge, so `PathSecurity` is not applied
//!   to provider paths.
//!
//! Cohesive mechanism: the write operations share path security and the
//! filesystem writer surface; CopyDirectoryRecursive is used only by CopyImpl.

use std::{
	path::PathBuf,
	sync::atomic::{AtomicU64, Ordering},
};

use Common::{Error::Common as Error_Common, FileSystem::DTO::Type};
use serde_json::Value;
use tokio::fs;

use super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;

/// Writes `content` to `path` with create/overwrite semantics.
///
/// # Errors
///
/// Returns `Err` when path security rejects `path`, `content` exceeds 1 GB,
/// the target exists without `overwrite`, the target is missing without
/// `create`, or IO fails.
pub(super) async fn WriteFileImpl(
	env:&MountainEnvironment,

	path:&PathBuf,

	content:Vec<u8>,

	create:bool,

	overwrite:bool,
) -> Result<(), Error_Common::Enum> {
	Utility::PathSecurity::Fn(&env.ApplicationState, path)?;

	// Validate that Content is not excessively large to prevent memory issues
	if content.len() > 1024 * 1024 * 1024 {
		// 1 GB limit
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"Content".to_string(),
			Reason:"Content exceeds maximum size limit of 1GB".to_string(),
		});
	}

	let path_exists = fs::try_exists(path).await.unwrap_or(false);

	if path_exists && !overwrite {
		return Err(Error_Common::Enum::FileSystemFileExists(path.clone()));
	}

	M!(Guard(
		path_exists || create,
		Error_Common::Enum::FileSystemNotFound(path.clone())
	));

	// Create parent directories if they don't exist
	match path.parent() {
		Some(parent_directory) => {
			if !fs::try_exists(parent_directory).await.unwrap_or(false) {
				fs::create_dir_all(parent_directory).await.map_err(
					|error| {
						Error_Common::Enum::FromStandardIOError(
							error,
							parent_directory.to_path_buf(),
							"WriteFile.CreateParent",
						)
					},
				)?;
			}
		},

		None => {},
	}

	// Stage in a sibling temporary file and rename over the target so an
	// interrupted write leaves the previous file intact. The counter keeps
	// concurrent writes to the same path from sharing a staging file.
	static TempCounter:AtomicU64 = AtomicU64::new(0);

	let TempPath = match path.file_name() {
		Some(Name) => {
			let mut TempName = std::ffi::OsString::from(Name);

			TempName.push(format!(
				".tmp-{}-{}",
				std::process::id(),
				TempCounter.fetch_add(1, Ordering::Relaxed)
			));

			path.with_file_name(TempName)
		},

		// No file name (e.g. a filesystem root): fall back to a direct write.
		None => path.clone(),
	};

	if let Err(Error) = fs::write(&TempPath, &content).await {
		let _ = fs::remove_file(&TempPath).await;

		return Err(Error_Common::Enum::FromStandardIOError(
			Error,
			path.clone(),
			"WriteFile",
		));
	}

	if TempPath != *path {
		if let Err(Error) = fs::rename(&TempPath, path).await {
			let _ = fs::remove_file(&TempPath).await;

			return Err(Error_Common::Enum::FromStandardIOError(
				Error,
				path.clone(),
				"WriteFile.Rename",
			));
		}
	}

	Ok(())
}

/// Creates a directory at `path`, recursively when `recursive`.
///
/// # Errors
///
/// Returns `Err` when path security rejects `path`, the parent is a file, or
/// directory creation fails.
pub(super) async fn CreateDirectoryImpl(
	env:&MountainEnvironment,

	path:&PathBuf,

	recursive:bool,
) -> Result<(), Error_Common::Enum> {
	Utility::PathSecurity::Fn(&env.ApplicationState, path)?;

	// Validate that parent path doesn't point to a file
	match path.parent().filter(|p| !p.as_os_str().is_empty()) {
		Some(parent_path) => {
			if fs::try_exists(parent_path).await.unwrap_or(false) {
				if fs::metadata(parent_path)
					.await
					.map_err(|error| {
						Error_Common::Enum::FromStandardIOError(
							error,
							parent_path.to_path_buf(),
							"CreateDirectory.ParentStat",
						)
					})?
					.is_file()
				{
					return Err(Error_Common::Enum::InvalidArgument {
						ArgumentName:"Path".to_string(),
						Reason:format!(
							"Cannot create directory: parent path is a file: \
							 {}",
							parent_path.display()
						),
					});
				}
			}
		},

		None => {},
	}

	(if recursive {
		fs::create_dir_all(path).await
	} else {
		fs::create_dir(path).await
	})
	.map_err(|error| {
		Error_Common::Enum::FromStandardIOError(
			error,
			path.clone(),
			"CreateDirectory",
		)
	})
}

/// Deletes a file or directory at `path`, recursively when `recursive`.
///
/// `use_trash` moves the path to the OS trash first and falls back to direct
/// deletion when the host trash command is unavailable. A missing path returns
/// `Ok(())`.
///
/// # Errors
///
/// Returns `Err` when path security rejects `path` or deletion fails.
pub(super) async fn DeleteImpl(
	env:&MountainEnvironment,

	path:&PathBuf,

	recursive:bool,

	use_trash:bool,
) -> Result<(), Error_Common::Enum> {
	Utility::PathSecurity::Fn(&env.ApplicationState, path)?;

	if use_trash {
		match crate::IPC::WindServiceHandlers::NativeHost::MoveItemToTrash::Fn(
			vec![serde_json::json!(path.to_string_lossy())],
		)
		.await
		{
			Ok(Value) if Value.as_bool() == Some(true) => {
				return Ok(());
			},

			Other => {
				dev_log!(
					"file",
					"warn: [FileSystemProvider] trash for {} unavailable ({:?}); \
					 deleting directly",
					path.display(),
					Other
				);
			},
		}
	}

	match fs::metadata(path).await {
		Ok(metadata) => {
			(if metadata.is_dir() {
				if recursive {
					fs::remove_dir_all(path).await
				} else {
					fs::remove_dir(path).await
				}
			} else {
				fs::remove_file(path).await
			})
			.map_err(|error| {
				Error_Common::Enum::FromStandardIOError(
					error,
					path.clone(),
					"Delete",
				)
			})
		},

		// Idempotent success
		Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),

		Err(error) => {
			Err(Error_Common::Enum::FromStandardIOError(
				error,
				path.clone(),
				"Delete.Stat",
			))
		},
	}
}

/// Renames `source` to `Target`, refusing an existing target unless
/// `overwrite`.
///
/// # Errors
///
/// Returns `Err` when path security rejects either path, the target exists
/// without `overwrite`, or the rename fails.
pub(super) async fn RenameImpl(
	env:&MountainEnvironment,

	source:&PathBuf,

	Target:&PathBuf,

	overwrite:bool,
) -> Result<(), Error_Common::Enum> {
	Utility::PathSecurity::Fn(&env.ApplicationState, source)?;

	Utility::PathSecurity::Fn(&env.ApplicationState, Target)?;

	M!(Guard(
		overwrite || !fs::try_exists(Target).await.unwrap_or(false),
		Error_Common::Enum::FileSystemFileExists(Target.clone())
	));

	fs::rename(source, Target).await.map_err(|error| {
		Error_Common::Enum::FromStandardIOError(error, source.clone(), "Rename")
	})
}

/// Copies `source` to `Target`, recursively for directories.
///
/// # Errors
///
/// Returns `Err` when path security rejects either path, the source is
/// missing, copying to itself, the target exists without `overwrite`, or IO
/// fails.
pub(super) async fn CopyImpl(
	env:&MountainEnvironment,

	source:&PathBuf,

	Target:&PathBuf,

	overwrite:bool,
) -> Result<(), Error_Common::Enum> {
	Utility::PathSecurity::Fn(&env.ApplicationState, source)?;

	Utility::PathSecurity::Fn(&env.ApplicationState, Target)?;

	// Validate that source exists
	M!(Guard(
		fs::try_exists(source).await.unwrap_or(false),
		Error_Common::Enum::FileSystemNotFound(source.clone())
	));

	// Call StatFileImpl from the ReadOperations module
	let source_metadata =
		super::ReadOperations::StatFileImpl(env, source).await?;

	let SourceIsDir =
		(source_metadata.FileType & Type::Enum::Directory as u8) != 0;

	// Prevent copying file/dir to itself (which would truncate or
	// recursively explode).
	if fs::canonicalize(source).await.ok().as_ref()
		== fs::canonicalize(Target).await.ok().as_ref()
	{
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"Target".to_string(),
			Reason:"Cannot copy file to itself".to_string(),
		});
	}

	M!(Guard(
		overwrite || !fs::try_exists(Target).await.unwrap_or(false),
		Error_Common::Enum::FileSystemFileExists(Target.clone())
	));

	// Create target parent directory if needed (works for both file
	// and directory copies; the directory copy below also creates
	// the target itself).
	match Target.parent() {
		Some(target_parent) => {
			if !fs::try_exists(target_parent).await.unwrap_or(false) {
				fs::create_dir_all(target_parent).await.map_err(|error| {
					Error_Common::Enum::FromStandardIOError(
						error,
						target_parent.to_path_buf(),
						"Copy.CreateTargetParent",
					)
				})?;
			}
		},

		None => {},
	}

	if SourceIsDir {
		// Recursive directory copy. Walks the source tree iteratively
		// (avoids deep async recursion blowing the stack on
		// pathological depths) and re-creates each entry under the
		// target. Symlinks are followed to match VS Code's
		// `IFileService.copy`.
		return CopyDirectoryRecursive(source, Target, overwrite).await;
	}

	fs::copy(source, Target).await.map(|_| ()).map_err(|error| {
		Error_Common::Enum::FromStandardIOError(error, source.clone(), "Copy")
	})
}

/// Recursively copies a directory tree from `source` into `target`.
/// Iterative (uses an explicit stack of `(SrcDir, DstDir)`) so it
/// cannot blow the Tokio task stack on very deep trees. Files inside
/// reuse `tokio::fs::copy`; directories are created with `create_dir`.
/// Symlinks are dereferenced.
///
/// # Errors
///
/// Returns `Err` when a directory or file operation fails or a file target
/// exists without `overwrite`.
async fn CopyDirectoryRecursive(
	source:&PathBuf,

	Target:&PathBuf,

	overwrite:bool,
) -> Result<(), Error_Common::Enum> {
	// Pre-create the top-level target dir.
	if !fs::try_exists(Target).await.unwrap_or(false) {
		fs::create_dir(Target).await.map_err(|error| {
			Error_Common::Enum::FromStandardIOError(
				error,
				Target.clone(),
				"Copy.CreateTargetRoot",
			)
		})?;
	}

	let mut Stack:Vec<(PathBuf, PathBuf)> =
		vec![(source.clone(), Target.clone())];

	while let Some((SrcDir, DstDir)) = Stack.pop() {
		let mut Entries = fs::read_dir(&SrcDir).await.map_err(|error| {
			Error_Common::Enum::FromStandardIOError(
				error,
				SrcDir.clone(),
				"Copy.ReadDir",
			)
		})?;

		while let Some(Entry) = Entries.next_entry().await.map_err(|error| {
			Error_Common::Enum::FromStandardIOError(
				error,
				SrcDir.clone(),
				"Copy.NextEntry",
			)
		})? {
			let Name = Entry.file_name();

			let SrcPath = SrcDir.join(&Name);

			let DstPath = DstDir.join(&Name);

			let FileType = Entry.file_type().await.map_err(|error| {
				Error_Common::Enum::FromStandardIOError(
					error,
					SrcPath.clone(),
					"Copy.FileType",
				)
			})?;

			if FileType.is_dir() {
				if !fs::try_exists(&DstPath).await.unwrap_or(false) {
					fs::create_dir(&DstPath).await.map_err(|error| {
						Error_Common::Enum::FromStandardIOError(
							error,
							DstPath.clone(),
							"Copy.CreateSubDir",
						)
					})?;
				}

				Stack.push((SrcPath, DstPath));
			} else {
				if !overwrite && fs::try_exists(&DstPath).await.unwrap_or(false)
				{
					return Err(Error_Common::Enum::FileSystemFileExists(
						DstPath,
					));
				}

				fs::copy(&SrcPath, &DstPath).await.map_err(|error| {
					Error_Common::Enum::FromStandardIOError(
						error,
						SrcPath.clone(),
						"Copy.CopyFile",
					)
				})?;
			}
		}
	}

	Ok(())
}

/// Creates an empty file at `path` without overwriting an existing file.
///
/// # Errors
///
/// Returns `Err` when path security rejects `path`, the file already exists,
/// or IO fails.
pub(super) async fn CreateFileImpl(
	env:&MountainEnvironment,

	path:&PathBuf,
) -> Result<(), Error_Common::Enum> {
	let Text = path.to_string_lossy();

	if let Some(Scheme) = super::Registry::SchemeOf(&Text) {
		let Registration =
			super::Registry::Lookup(&Scheme).ok_or_else(|| {
				Error_Common::Enum::InvalidArgument {
					ArgumentName:"Path".to_string(),

					Reason:super::Registry::UnsupportedSchemeMessage(&Scheme),
				}
			})?;

		return super::Bridge::WriteFile(
			&Registration,
			super::Registry::Components(&Text),
			Vec::new(),
			serde_json::json!({ "create": true, "overwrite": false }),
		)
		.await
		.map_err(|Reason| Error_Common::Enum::IPCError { Description:Reason });
	}

	// Use WriteFile with an empty Vec, ensuring creation without overwrite.
	// This ensures proper parent directory creation and path validation.
	WriteFileImpl(env, path, vec![], true, false).await
}
