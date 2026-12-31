//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Archive::Extract::ExtractPayload: ExtractPayload

/// Extracts the `extension/` subtree of the archive into `InstalledAt`,
/// rejecting zip-slip entries and promoting executable bits on Unix.
pub(in crate::ExtensionManagement::VSIXInstaller) fn Fn(
	VSIXPath:&Path,

	InstalledAt:&Path,
) -> Result<(), InstallError::ContractInstallError> {
	let mut Archive =
		ZipArchive::new(File::open(VSIXPath).map_err(|Error| {
			InstallError::ContractInstallError::ArchiveRead(Error.to_string())
		})?)
		.map_err(|Error| InstallError::ContractInstallError::ArchiveRead(Error.to_string()))?;

	fs::create_dir_all(InstalledAt)
		.map_err(|Error| InstallError::ContractInstallError::FilesystemIO(Error.to_string()))?;

	for Index in 0..Archive.len() {
		let mut Entry = Archive.by_index(Index).map_err(|Error| {
			InstallError::ContractInstallError::ArchiveRead(Error.to_string())
		})?;

		let EntryName = Entry
			.name()
			.map_err(|Error| {
				InstallError::ContractInstallError::ArchiveRead(Error.to_string())
			})?
			.to_string();

		// Guard against zip-slip: `enclosed_name` resolves the archive name to
		// a relative path and returns `None` for an absolute path, a drive
		// prefix, or any `..` component. A lexical
		// `Target.starts_with(InstalledAt)` check does not catch `..`:
		// `join` keeps the `..` component and `starts_with` compares
		// components without normalising it.
		let SafeName = match Entry.enclosed_name() {
			Some(Name) => Name,

			None => {
				return Err(InstallError::ContractInstallError::ArchiveRead(format!(
					"zip-slip entry rejected: {}",
					EntryName
				)));
			},
		};

		// Only the `extension/...` subtree is the addon payload. Manifest-level
		// files (`[Content_Types].xml`, `extension.vsixmanifest`, `assets/`,
		// etc.) are VSIX packaging metadata and are not needed at runtime.
		let Stripped = match SafeName.strip_prefix(PayloadPrefix::Const) {
			Ok(Path) => {
				match Path.to_str() {
					Some(Text) if !Text.is_empty() => Text.to_string(),

					_ => continue,
				}
			},

			_ => continue,
		};

		let Target = InstalledAt.join(&Stripped);

		if Entry.is_dir() {
			fs::create_dir_all(&Target).map_err(|Error| {
				InstallError::ContractInstallError::FilesystemIO(Error.to_string())
			})?;

			continue;
		}

		match Target.parent() {
			Some(Parent) => {
				fs::create_dir_all(Parent).map_err(|Error| {
					InstallError::ContractInstallError::FilesystemIO(Error.to_string())
				})?;
			},

			None => {},
		}

		let mut Output = File::create(&Target).map_err(|Error| {
			InstallError::ContractInstallError::FilesystemIO(Error.to_string())
		})?;

		io::copy(&mut Entry, &mut Output).map_err(|Error| {
			InstallError::ContractInstallError::FilesystemIO(Error.to_string())
		})?;

		// Preserve Unix executable bits recorded in the VSIX. Extensions
		// that ship platform-native binaries (openai.chatgpt's `codex`,
		// language-server launchers, etc.) rely on the `0o755` mode being
		// carried through the zip. Without this, the child `spawn()`
		// inside the extension fails with `EACCES` because the freshly
		// written file has only the default `0o644` read/write mode.
		#[cfg(unix)]
		{
			let PermissionBits =
				Entry.unix_mode().map(|Mode| Mode & 0o777).unwrap_or(0);

			// Promote executable bit whenever the payload is a native
			// binary the extension will spawn. Heuristics, in order:
			//   1. Zip already recorded any exec bit (user/group/other).
			//   2. Path lives under a `bin/` segment (vscode convention for
			//      shipped CLI tools: openai.chatgpt's `bin/<triple>/codex`,
			//      rust-analyzer's `bin/ra_lsp`, Dart-Code's `bin/dart`, ...).
			//   3. First two bytes match a known executable magic number:
			//      Mach-O (`\xCF\xFA\xED\xFE` / `\xCE\xFA\xED\xFE` / fat
			//      `\xCA\xFE\xBA\xBE`), ELF (`\x7FELF`), or shebang (`#!`).
			//      Some zip creators drop all mode bits; the magic-number probe
			//      is the only way to tell before the extension tries to spawn
			//      the file.
			// Directory segments that conventionally hold spawnable
			// binaries: VS Code's `bin/`, language-server `server/`
			// (rust-analyzer, ruby-lsp, jdt-ls, gopls), .NET's
			// `tools/`, OmniSharp's `omnisharp/`, debug-adapter
			// `adapter/`, native-host `native/`. Match any path
			// segment, not just the leading one - many VSIXes nest
			// like `out/server/...` or `dist/bin/...`.

			let LooksExecutable = if (PermissionBits & 0o111 != 0)
				|| Stripped.split('/').any(|Segment| {
					matches!(
						Segment,
						"bin"
							| "server"
							| "tools"
							| "omnisharp"
							| "adapter"
							| "native"
					)
				}) {
				true
			} else {
				let mut Probe = [0u8; 4];

				match std::fs::File::open(&Target).and_then(|mut Handle| {
					use std::io::Read as IORead;

					IORead::read(&mut Handle, &mut Probe)
						.map(|BytesRead| (BytesRead, Probe))
				}) {
					Ok((BytesRead, Bytes)) if BytesRead >= 2 => {
						(&Bytes[..2] == b"#!")
							|| (BytesRead >= 4 && &Bytes[..4] == b"\x7FELF")
							|| (BytesRead >= 4
								&& matches!(
									&Bytes[..4],
									b"\xCF\xFA\xED\xFE"
										| b"\xCE\xFA\xED\xFE"
										| b"\xFE\xED\xFA\xCF"
										| b"\xFE\xED\xFA\xCE"
										| b"\xCA\xFE\xBA\xBE"
										| b"\xBE\xBA\xFE\xCA"
								))
					},

					_ => false,
				}
			};

			let _ = fs::set_permissions(
				&Target,
				fs::Permissions::from_mode(if LooksExecutable {
					(PermissionBits | 0o755) & 0o755
				} else {
					(PermissionBits | 0o644) & 0o755
				}),
			);

			use std::os::unix::fs::PermissionsExt;
		}
	}

	Ok(())
}

use std::{
	fs::{self, File},
	io::{self, Read},
	path::{Path, PathBuf},
	sync::atomic::{AtomicU64, Ordering},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::Value;
use zip::ZipArchive;
use Common::Probe::VSIX::{ManifestEntry, PayloadPrefix};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	ExtensionManagement::VSIXInstaller::Contract::InstallError,
	dev_log,
};
