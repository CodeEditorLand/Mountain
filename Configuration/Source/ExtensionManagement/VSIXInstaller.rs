//! # LibraryMountain::ExtensionManagement::VSIXInstaller: VSIX archive installation
//!
//! ## Contract
//!
//! - `InstallVSIX(<VSIXPath>, <InstallRoot>) -> Result<InstallOutcome,
//!   InstallError>`: reads `extension/package.json` facts, installs the
//!   `extension/` payload under `<InstallRoot>/<publisher>.<name>-<version>`,
//!   reuses a valid existing install (healing executable bits) or replaces an
//!   unreadable one, sets `IsBuiltin = false`, and returns the outcome.
//!   Extraction goes to a sibling staging directory and is swapped into place
//!   only after the staged manifest parses; a failed extraction, manifest or
//!   swap leaves the previous install intact (mechanism: staging + rename).
//! - `InstallVSIX_WithPlatform(<VSIXPath>, <InstallRoot>, <TargetPlatform>)`:
//!   the same install for a platform-specific VSIX. A concrete platform is
//!   appended to the install directory
//!   (`<publisher>.<name>-<version>-<targetPlatform>`) and stamped on the
//!   returned description; `universal`/`undefined`/absent keep the plain
//!   directory.
//! - `Verify_SHA256(<Path>, <ExpectedHex>) -> Result<(), InstallError>`:
//!   compares the SHA-256 of a VSIX file against an expected digest and fails
//!   with `ChecksumMismatch` when they differ; an empty expected digest is a
//!   no-op.
//! - `Verify_Signature(<Path>) -> Result<(), InstallError>`: the explicit
//!   unsupported exit for VSIX CMS/PKCS#7 signature verification. It refuses
//!   with `SignatureUnsupported` because no CMS/PKCS#7 verifier exists in this
//!   crate's dependencies; callers that require a verified signature get a
//!   named error instead of a silent pass.
//! - `UninstallExtension(<InstallDir>) -> Result<(), InstallError>`:
//!   recursively deletes the install directory; `Ok` when already absent.
//! - `ReadFullManifest(<VSIXPath>) -> Result<Value, InstallError>`: reads and
//!   parses `extension/package.json` without extracting or resolving NLS.
//! - `HealExecutableBits(<InstalledAt>)` (Unix): promotes executable bits on
//!   files matching the bin-segment or executable-magic heuristic, skipping
//!   `node_modules`; errors are swallowed.
//! - Refuses a missing source with `InstallError::SourceMissing`, archive,
//!   manifest or field failures with `ArchiveRead`/`ManifestMissing`/
//!   `ManifestFieldMissing`, an unsafe publisher/name/version field with
//!   `ManifestFieldInvalid`, IO failures with `FilesystemIO` (mechanism:
//!   `Result`/`map_err`), and zip-slip entries with `ArchiveRead`.
//!
//! ## Limits
//!
//! - Does not verify a VSIX signature or checksum, and does not resolve NLS
//!   placeholders in the manifest. `Verify_SHA256` is a hook the install
//!   callers run when gallery metadata or an install request carries a digest;
//!   `InstallVSIX` itself does not know the expected digest. Signature
//!   verification is not implemented (no CMS/PKCS#7 verifier is available in
//!   this crate's dependencies); `Verify_Signature` is the explicit refusal a
//!   caller uses when it must verify one.
//! - An existing install whose manifest parses is returned as-is without
//!   comparing VSIX contents.
//! - A crash between the staging rename and the backup cleanup can leave a
//!   hidden `.<publisher>.<name>-<version>.backup-*` directory under the
//!   install root; the next install does not sweep it.
//! - `HealExecutableBits` is Unix-only and best-effort.

use std::{
	fs::{self, File},
	io::{self, Read},
	path::{Path, PathBuf},
	sync::atomic::{AtomicU64, Ordering},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::Value;
use sha2::{Digest as _, Sha256};
use zip::ZipArchive;
use Common::Probe::VSIX::{ManifestEntry, PayloadPrefix};

use crate::{
	ApplicationState::DTO::ExtensionDescriptionStateDTO::ExtensionDescriptionStateDTO,
	dev_log,
};

/// Everything an IPC handler needs after a successful install.
#[derive(Debug)]
pub struct InstallOutcome {
	/// `<publisher>.<name>` - the canonical identifier string.
	pub Identifier:String,

	/// Semver string from the manifest.
	pub Version:String,

	/// Extracted target directory on disk.
	pub InstalledAt:PathBuf,

	/// Fully-populated DTO, ready to `AddOrUpdate` in ScannedExtensions.
	pub Description:ExtensionDescriptionStateDTO,
}

/// Manifest facts we need before we start writing files.
struct ManifestFacts {
	/// Publisher name from the manifest.
	Publisher:String,

	/// Extension name from the manifest.
	Name:String,

	/// Version string from the manifest.
	Version:String,
}

/// Errors distinct enough that the IPC handler can produce useful messages
/// without a `Error::Common::Enum` cast. Flattened to String at the handler
/// boundary.
#[derive(Debug, thiserror::Error)]
pub enum InstallError {
	/// The VSIX path does not exist.
	#[error("VSIX path '{0}' does not exist")]
	SourceMissing(PathBuf),

	/// The archive could not be opened or read.
	#[error("VSIX archive read failure: {0}")]
	ArchiveRead(String),

	/// `extension/package.json` is missing or unreadable.
	#[error("VSIX manifest missing or unreadable: {0}")]
	ManifestMissing(String),

	/// A required manifest field is missing or empty.
	#[error("VSIX manifest missing required field '{0}'")]
	ManifestFieldMissing(&'static str),

	/// A manifest field contains an empty, dot-only, separator-bearing or
	/// reserved value that must not become part of the install path.
	#[error("VSIX manifest field '{0}' is invalid")]
	ManifestFieldInvalid(&'static str),

	/// Filesystem operation failed during install.
	#[error("Filesystem error during install: {0}")]
	FilesystemIO(String),

	/// The VSIX file's SHA-256 does not match the expected digest.
	#[error("VSIX checksum mismatch: expected {Expected}, got {Actual}")]
	ChecksumMismatch { Expected:String, Actual:String },

	/// The caller required a VSIX CMS/PKCS#7 signature verification, which this
	/// build cannot perform.
	#[error(
		"VSIX signature verification is unsupported for '{0}': no CMS/PKCS#7 verifier is available"
	)]
	SignatureUnsupported(String),
}

/// Monotonic suffix for staging/backup directory names.
static Staging_Counter:AtomicU64 = AtomicU64::new(0);

/// A unique hidden sibling name under the install root for one staging or
/// backup directory.
fn Sibling_Name(Base:&str, Kind:&str) -> String {
	let Stamp = SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.map(|Each| Each.as_nanos())
		.unwrap_or(0);

	format!(
		".{Base}.{Kind}-{}-{Stamp}-{}",
		std::process::id(),
		Staging_Counter.fetch_add(1, Ordering::Relaxed)
	)
}

/// Rejects an empty, whitespace-padded, dot-only, separator-bearing, reserved
/// or overlong manifest field. Publisher, name and version become one
/// directory name under the install root, so a value carrying `/`, `\`, `..`
/// or a Windows-reserved character must never reach `Path::join`.
fn Validate_Field(Field:&'static str, Value:&str) -> Result<(), InstallError> {
	if Value.is_empty()
		|| Value.trim() != Value
		|| Value == "."
		|| Value == ".."
	{
		return Err(InstallError::ManifestFieldInvalid(Field));
	}

	if Value.chars().any(|Character| {
		Character.is_control()
			|| matches!(
				Character,
				'/' | '\\' | '<' | '>' | ':' | '"' | '|' | '?' | '*'
			)
	}) {
		return Err(InstallError::ManifestFieldInvalid(Field));
	}

	if Value.len() > 200 || Value.ends_with('.') {
		return Err(InstallError::ManifestFieldInvalid(Field));
	}

	Ok(())
}

/// Open `VSIXPath` and install its payload under `InstallRoot`. On success the
/// caller receives the new identifier, install directory, and a DTO ready
/// for `ScannedExtensionCollection::AddOrUpdate`.
///
/// # Errors
///
/// Returns `InstallError` for a missing source, archive/manifest failure, a
/// missing manifest field, a rejected zip-slip entry or a filesystem failure.
pub fn InstallVSIX(
	VSIXPath:&Path,

	InstallRoot:&Path,
) -> Result<InstallOutcome, InstallError> {
	InstallVSIX_WithPlatform(VSIXPath, InstallRoot, None)
}

/// Open `VSIXPath` and install its payload under `InstallRoot` for one target
/// platform. See `InstallVSIX`; a concrete platform selects the
/// `<publisher>.<name>-<version>-<platform>` directory and is stamped on the
/// returned description.
///
/// # Errors
///
/// Same as `InstallVSIX`.
pub fn InstallVSIX_WithPlatform(
	VSIXPath:&Path,

	InstallRoot:&Path,

	TargetPlatform:Option<&str>,
) -> Result<InstallOutcome, InstallError> {
	M!(Guard(
		VSIXPath.exists(),
		InstallError::SourceMissing(VSIXPath.to_path_buf())
	));

	let Facts = ReadManifestFacts(VSIXPath)?;

	let Platform = TargetPlatform
		.and_then(Normalise_Platform)
		.or_else(|| Platform_From_VSIX_Name(VSIXPath));

	let Base = match &Platform {
		Some(Platform) => {
			format!(
				"{}.{}-{}-{}",
				Facts.Publisher, Facts.Name, Facts.Version, Platform
			)
		},

		None => {
			format!("{}.{}-{}", Facts.Publisher, Facts.Name, Facts.Version)
		},
	};

	let InstalledAt = InstallRoot.join(Base.as_str());

	let Identifier = format!("{}.{}", Facts.Publisher, Facts.Name);

	// Idempotent reinstall: if the target directory already holds the same
	// <publisher>.<name>-<version>, skip extraction and surface the existing
	// install as a success. Reading the on-disk manifest handles the edge
	// case where the directory was left in a half-written state by an earlier
	// crash - BuildDescription will Err, and we fall through to re-extract.
	if InstalledAt.exists() {
		match BuildDescription(&InstalledAt) {
			Ok(mut Description) => {
				Description.TargetPlatform =
					Platform.clone().or(Description.TargetPlatform);

				// Retroactively heal exec bits on existing installs. Older
				// VSIX installs predating the magic-number / bin-path
				// promotion left native binaries (rust-analyzer's
				// `server/rust-analyzer`, openai.chatgpt's
				// `bin/<triple>/codex`, etc.) at 0o644 - the extension's
				// own `child_process.spawn(...)` then fails with EACCES
				// even though the file is intact on disk. Walk the install
				// tree once and chmod +x anything matching the same
				// heuristic ExtractPayload uses for fresh installs.
				#[cfg(unix)]
				HealExecutableBits(&InstalledAt);

				dev_log!(
					"extensions",
					"[VSIXInstaller] Reinstall no-op - '{}' v{} already \
					 present at {}",
					Identifier,
					Facts.Version,
					InstalledAt.display()
				);

				return Ok(InstallOutcome {
					Description,
					Identifier,
					InstalledAt,
					Version:Facts.Version,
				});
			},

			Err(_) => {},
		}

		// Corrupt / partial previous install - replace it with the staged
		// payload below once extraction succeeds.
		dev_log!(
			"extensions",
			"[VSIXInstaller] Existing install at {} is unreadable - \
			 reinstalling through a staging directory",
			InstalledAt.display()
		);
	}

	CreateParent(&InstalledAt)?;

	// Extract into a sibling staging directory and validate the staged
	// manifest before touching the real install. A corrupt archive, a
	// zip-slip entry or an unreadable manifest therefore leaves an existing
	// install (including one that failed the early parse) untouched.
	let Staging = InstallRoot.join(Sibling_Name(&Base, "staging"));

	let _ = fs::remove_dir_all(&Staging);

	if let Err(Error) = ExtractPayload(VSIXPath, &Staging) {
		let _ = fs::remove_dir_all(&Staging);

		return Err(Error);
	}

	if let Err(Error) = BuildDescription(&Staging) {
		let _ = fs::remove_dir_all(&Staging);

		return Err(Error);
	}

	let Backup = match InstalledAt.exists() {
		true => Some(InstallRoot.join(Sibling_Name(&Base, "backup"))),

		false => None,
	};

	if let Some(BackupPath) = &Backup {
		if let Err(Error) = fs::rename(&InstalledAt, BackupPath) {
			let _ = fs::remove_dir_all(&Staging);

			return Err(InstallError::FilesystemIO(Error.to_string()));
		}
	}

	if let Err(Error) = fs::rename(&Staging, &InstalledAt) {
		if let Some(BackupPath) = &Backup {
			let _ = fs::rename(BackupPath, &InstalledAt);
		}

		let _ = fs::remove_dir_all(&Staging);

		return Err(InstallError::FilesystemIO(Error.to_string()));
	}

	let mut Description = match BuildDescription(&InstalledAt) {
		Ok(Description) => Description,

		Err(Error) => {
			// The staged manifest parsed, so this should be unreachable in
			// practice; restore the previous install if it existed.
			let _ = fs::remove_dir_all(&InstalledAt);

			if let Some(BackupPath) = &Backup {
				let _ = fs::rename(BackupPath, &InstalledAt);
			}

			return Err(Error);
		},
	};

	Description.TargetPlatform =
		Platform.clone().or(Description.TargetPlatform);

	if let Some(BackupPath) = &Backup {
		if let Err(Error) = fs::remove_dir_all(BackupPath) {
			dev_log!(
				"extensions",
				"warn: [VSIXInstaller] could not remove backup {}: {}",
				BackupPath.display(),
				Error
			);
		}
	}

	dev_log!(
		"extensions",
		"[VSIXInstaller] Installed '{}' v{} at {}",
		Identifier,
		Facts.Version,
		InstalledAt.display()
	);

	Ok(InstallOutcome {
		Description,
		Identifier,
		InstalledAt,
		Version:Facts.Version,
	})
}

/// Delete the install directory. Returns `Ok` if the path was already absent.
///
/// # Errors
///
/// Returns `InstallError::FilesystemIO` when removal fails.
pub fn UninstallExtension(InstallDir:&Path) -> Result<(), InstallError> {
	if !InstallDir.exists() {
		dev_log!(
			"extensions",
			"[VSIXInstaller] Uninstall skipped - {} already absent",
			InstallDir.display()
		);

		return Ok(());
	}

	fs::remove_dir_all(InstallDir)
		.map_err(|Error| InstallError::FilesystemIO(Error.to_string()))?;

	dev_log!(
		"extensions",
		"[VSIXInstaller] Uninstalled {}",
		InstallDir.display()
	);

	Ok(())
}

/// Compares the SHA-256 of the file at `Path` with `Expected` (hex,
/// case-insensitive). An empty expected digest is a no-op.
///
/// # Errors
///
/// Returns `InstallError::FilesystemIO` when the file cannot be read and
/// `InstallError::ChecksumMismatch` when the digests differ.
pub fn Verify_SHA256(Path:&Path, Expected:&str) -> Result<(), InstallError> {
	let Expected = Expected.trim();

	if Expected.is_empty() {
		return Ok(());
	}

	let Bytes = fs::read(Path)
		.map_err(|Error| InstallError::FilesystemIO(Error.to_string()))?;

	let Actual = hex::encode(Sha256::digest(&Bytes));

	if !Actual.eq_ignore_ascii_case(Expected) {
		return Err(InstallError::ChecksumMismatch {
			Expected:Expected.to_string(),
			Actual,
		});
	}

	Ok(())
}

/// Explicit unsupported exit for VSIX CMS/PKCS#7 signature verification.
///
/// # Errors
///
/// Returns `InstallError::SourceMissing` when the VSIX path does not exist and
/// `InstallError::SignatureUnsupported` otherwise: this crate carries no
/// CMS/PKCS#7 verifier, so a caller that requires a verified signature is
/// refused by name rather than given a silent pass.
pub fn Verify_Signature(Path:&Path) -> Result<(), InstallError> {
	if !Path.exists() {
		return Err(InstallError::SourceMissing(Path.to_path_buf()));
	}

	Err(InstallError::SignatureUnsupported(Path.display().to_string()))
}

/// Normalises a requested target platform; `universal`, `undefined`, `unknown`
/// and unsafe values mean a universal install (`None`).
fn Normalise_Platform(Raw:&str) -> Option<String> {
	let Text = Raw.trim().to_lowercase();

	if Text.is_empty()
		|| matches!(Text.as_str(), "universal" | "undefined" | "unknown")
	{
		return None;
	}

	if Text.len() > 64
		|| !Text.chars().all(|Character| {
			Character.is_ascii_alphanumeric()
				|| matches!(Character, '-' | '_' | '.')
		}) {
		return None;
	}

	Some(Text)
}

/// The platform encoded in a VSIX file name: gallery cache
/// `<publisher>.<name>-<version>@<platform>.vsix` or VS Code's download
/// `<publisher>.<name>-<version>-<platform>.vsix`.
fn Platform_From_VSIX_Name(VSIXPath:&Path) -> Option<String> {
	let Stem = VSIXPath.file_stem()?.to_str()?;

	if let Some((_, Platform)) = Stem.rsplit_once('@') {
		if let Some(Platform) = Normalise_Platform(Platform) {
			return Some(Platform);
		}
	}

	// VS Code's own download naming uses `-<platform>.vsix`
	// (`publisher.name-1.2.3-win32-x64.vsix`); try every dash suffix that
	// looks like a concrete platform.
	for (Index, _) in Stem.match_indices('-') {
		let Candidate = Stem.get(Index + 1..)?;

		let Platform = match Normalise_Platform(Candidate) {
			Some(Platform) => Platform,

			None => continue,
		};

		if ["win32-", "linux-", "darwin-", "alpine-", "freebsd-", "web"]
			.iter()
			.any(|Prefix| Platform.starts_with(Prefix))
		{
			return Some(Platform);
		}
	}

	None
}

// --- Internals ----------------------------------------------------------

/// Reads publisher, name and version from the archive manifest.
fn ReadManifestFacts(VSIXPath:&Path) -> Result<ManifestFacts, InstallError> {
	let Manifest = ReadFullManifest(VSIXPath)?;

	let Publisher = ReadStringField(&Manifest, "publisher")?;

	let Name = ReadStringField(&Manifest, "name")?;

	let Version = ReadStringField(&Manifest, "version")?;

	Validate_Field("publisher", &Publisher)?;

	Validate_Field("name", &Name)?;

	Validate_Field("version", &Version)?;

	Ok(ManifestFacts { Name, Publisher, Version })
}

/// Read the full `extension/package.json` from a `.vsix` without extracting
/// the archive to disk. Used by the IPC `extensions:getManifest` handler so
/// the "Install from VSIX..." preview dialog and drag-and-drop flow can inspect
/// a manifest before the user confirms installation.
/// The returned value is the raw parsed JSON (`serde_json::Value`) - callers
/// can project it into VS Code's `IExtensionManifest` shape. No NLS bundle
/// resolution is performed here (the renderer only needs publisher/name/
/// version/displayName for the preview UI, and NLS keys would require
/// unpacking `package.nls.json` from the archive too).
///
/// # Errors
///
/// Returns `InstallError::ArchiveRead` when the archive cannot be opened and
/// `InstallError::ManifestMissing` when the manifest is absent, unreadable or
/// not valid JSON.
pub fn ReadFullManifest(VSIXPath:&Path) -> Result<Value, InstallError> {
	let mut Archive = ZipArchive::new(
		File::open(VSIXPath)
			.map_err(|Error| InstallError::ArchiveRead(Error.to_string()))?,
	)
	.map_err(|Error| InstallError::ArchiveRead(Error.to_string()))?;

	let mut Entry = Archive
		.by_name(ManifestEntry)
		.map_err(|Error| InstallError::ManifestMissing(Error.to_string()))?;

	let mut Raw = String::new();

	Entry
		.read_to_string(&mut Raw)
		.map_err(|Error| InstallError::ManifestMissing(Error.to_string()))?;

	serde_json::from_str(&Raw)
		.map_err(|Error| InstallError::ManifestMissing(Error.to_string()))
}

/// Returns a non-empty string field from a manifest value.
fn ReadStringField(
	Manifest:&Value,

	Field:&'static str,
) -> Result<String, InstallError> {
	Manifest
		.get(Field)
		.and_then(|Value| Value.as_str())
		.filter(|Value| !Value.is_empty())
		.map(str::to_owned)
		.ok_or(InstallError::ManifestFieldMissing(Field))
}

/// Creates the parent directory of the install path when present.
fn CreateParent(InstalledAt:&Path) -> Result<(), InstallError> {
	match InstalledAt.parent() {
		Some(Parent) => {
			fs::create_dir_all(Parent).map_err(|Error| {
				InstallError::FilesystemIO(Error.to_string())
			})?;
		},

		None => {},
	}

	Ok(())
}

/// Extracts the `extension/` subtree of the archive into `InstalledAt`,
/// rejecting zip-slip entries and promoting executable bits on Unix.
fn ExtractPayload(
	VSIXPath:&Path,

	InstalledAt:&Path,
) -> Result<(), InstallError> {
	let mut Archive = ZipArchive::new(
		File::open(VSIXPath)
			.map_err(|Error| InstallError::ArchiveRead(Error.to_string()))?,
	)
	.map_err(|Error| InstallError::ArchiveRead(Error.to_string()))?;

	fs::create_dir_all(InstalledAt)
		.map_err(|Error| InstallError::FilesystemIO(Error.to_string()))?;

	for Index in 0..Archive.len() {
		let mut Entry = Archive
			.by_index(Index)
			.map_err(|Error| InstallError::ArchiveRead(Error.to_string()))?;

		let EntryName = Entry
			.name()
			.map_err(|Error| InstallError::ArchiveRead(Error.to_string()))?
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
				return Err(InstallError::ArchiveRead(format!(
					"zip-slip entry rejected: {}",
					EntryName
				)));
			},
		};

		// Only the `extension/...` subtree is the addon payload. Manifest-level
		// files (`[Content_Types].xml`, `extension.vsixmanifest`, `assets/`,
		// etc.) are VSIX packaging metadata and are not needed at runtime.
		let Stripped = match SafeName.strip_prefix(PayloadPrefix) {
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
				InstallError::FilesystemIO(Error.to_string())
			})?;

			continue;
		}

		match Target.parent() {
			Some(Parent) => {
				fs::create_dir_all(Parent).map_err(|Error| {
					InstallError::FilesystemIO(Error.to_string())
				})?;
			},

			None => {},
		}

		let mut Output = File::create(&Target)
			.map_err(|Error| InstallError::FilesystemIO(Error.to_string()))?;

		io::copy(&mut Entry, &mut Output)
			.map_err(|Error| InstallError::FilesystemIO(Error.to_string()))?;

		// Preserve Unix executable bits recorded in the VSIX. Extensions
		// that ship platform-native binaries (openai.chatgpt's `codex`,
		// language-server launchers, etc.) rely on the `0o755` mode being
		// carried through the zip. Without this, the child `spawn()`
		// inside the extension fails with `EACCES` because the freshly
		// written file has only the default `0o644` read/write mode.
		#[cfg(unix)]
		{
			use std::os::unix::fs::PermissionsExt;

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
		}
	}

	Ok(())
}

/// Walk an installed extension directory and chmod +x any file that
/// matches the same executable heuristic as fresh installs. Used on the
/// idempotent reinstall path so users who installed extensions before
/// the exec-bit promotion landed don't need to manually `chmod` shipped
/// binaries (`rust-analyzer/server/rust-analyzer`,
/// `openai.chatgpt/bin/<triple>/codex`, `Dart-Code/bin/dart`, etc.).
/// Errors are swallowed - this is a best-effort heal, never the reason
/// an install fails. A file we can't open or stat just keeps its
/// existing mode and the extension's `spawn` will surface the same
/// EACCES it would have anyway.
#[cfg(unix)]
pub fn HealExecutableBits(InstalledAt:&Path) {
	use std::{io::Read, os::unix::fs::PermissionsExt};

	fn IsBinSegment(Segment:&std::ffi::OsStr) -> bool {
		matches!(
			M!(Let_Some(Segment.to_str(), Name, {
				return false;
			})),
			"bin" | "server" | "tools" | "omnisharp" | "adapter" | "native"
		)
	}

	fn LooksExecutable(Target:&Path, RelativeFromRoot:&Path) -> bool {
		if RelativeFromRoot
			.components()
			.any(|Component| IsBinSegment(Component.as_os_str()))
		{
			return true;
		}

		let Ok(mut Handle) = std::fs::File::open(Target) else {
			return false;
		};

		let mut Probe = [0u8; 4];

		let Ok(BytesRead) = Handle.read(&mut Probe) else {
			return false;
		};

		if BytesRead < 2 {
			return false;
		}

		(&Probe[..2] == b"#!")
			|| (BytesRead >= 4 && &Probe[..4] == b"\x7FELF")
			|| (BytesRead >= 4
				&& matches!(
					&Probe[..4],
					b"\xCF\xFA\xED\xFE"
						| b"\xCE\xFA\xED\xFE"
						| b"\xFE\xED\xFA\xCF"
						| b"\xFE\xED\xFA\xCE"
						| b"\xCA\xFE\xBA\xBE"
						| b"\xBE\xBA\xFE\xCA"
				))
	}

	fn Walk(Directory:&Path, Root:&Path, Healed:&mut usize) {
		let Ok(Entries) = std::fs::read_dir(Directory) else {
			return;
		};

		for Entry in Entries.flatten() {
			let Path = Entry.path();

			let Ok(Metadata) = Entry.metadata() else {
				continue;
			};

			if Metadata.is_dir() {
				// Skip the bundled-deps tree by name - chmod-ing every
				// file under node_modules is wasteful and chmod-ing
				// `.bin` shims is what the npm install lifecycle
				// already handles. If an extension genuinely needs a
				// binary inside node_modules executable, its postinstall
				// will mark it.
				if Entry.file_name() == "node_modules" {
					continue;
				}

				Walk(&Path, Root, Healed);

				continue;
			}

			let Ok(Relative) = Path.strip_prefix(Root) else {
				continue;
			};

			let Mode = Metadata.permissions().mode() & 0o777;

			if Mode & 0o100 != 0 {
				// Owner-exec already set; trust it.
				continue;
			}

			if !LooksExecutable(&Path, Relative) {
				continue;
			}

			if std::fs::set_permissions(
				&Path,
				std::fs::Permissions::from_mode((Mode | 0o755) & 0o755),
			)
			.is_ok()
			{
				*Healed += 1;
			}
		}
	}

	let mut Healed:usize = 0;

	Walk(InstalledAt, InstalledAt, &mut Healed);

	if Healed > 0 {
		dev_log!(
			"extensions",
			"[VSIXInstaller] Healed {} executable bit(s) under {}",
			Healed,
			InstalledAt.display()
		);
	}
}

/// Parses the installed `package.json` into a description DTO, stamping
/// `ExtensionLocation`, `Identifier` and `IsBuiltin = false`.
fn BuildDescription(
	InstalledAt:&Path,
) -> Result<ExtensionDescriptionStateDTO, InstallError> {
	let ManifestPath = InstalledAt.join("package.json");

	let Raw = fs::read_to_string(&ManifestPath)
		.map_err(|Error| InstallError::ManifestMissing(Error.to_string()))?;

	let mut ManifestValue:Value = serde_json::from_str(&Raw)
		.map_err(|Error| InstallError::ManifestMissing(Error.to_string()))?;

	let mut Description:ExtensionDescriptionStateDTO =
		serde_json::from_value(ManifestValue.clone()).map_err(|Error| {
			InstallError::ManifestMissing(Error.to_string())
		})?;

	// Canonical DTO value: a `file://` URL string without a trailing slash
	// (never null), matching `Scanner` and `LoadFromCache`.
	Description.ExtensionLocation = Value::String(
		crate::VSCode::base::common::uri::URI::file::URL(InstalledAt),
	);

	if Description.Identifier == Value::Null
		|| Description.Identifier == Value::Object(Default::default())
	{
		let Identifier = if Description.Publisher.is_empty() {
			Description.Name.clone()
		} else {
			format!("{}.{}", Description.Publisher, Description.Name)
		};

		Description.Identifier = serde_json::json!({ "value": Identifier });
	}

	Description.IsBuiltin = false;

	if Description.TargetPlatform.is_none() {
		Description.TargetPlatform = ManifestValue
			.get("__metadata")
			.and_then(|Metadata| Metadata.get("targetPlatform"))
			.and_then(Value::as_str)
			.and_then(Normalise_Platform);
	}

	if Description.InstalledTimestamp.is_none() {
		Description.InstalledTimestamp = ManifestValue
			.get("__metadata")
			.and_then(|Metadata| Metadata.get("installedTimestamp"))
			.and_then(Value::as_u64);
	}

	// The `let _ = &mut ManifestValue` binding is a no-op; it does not
	// re-serialise anything.
	let _ = &mut ManifestValue;

	Ok(Description)
}

/// Proves the manifest-field guard rejects every shape that could escape the
/// install root or collide with a reserved Windows name.
#[cfg(test)]
mod Test {
	use super::*;

	/// Ordinary registry values pass; path and reserved shapes do not.
	#[test]
	fn validates_manifest_fields() {
		assert!(Validate_Field("name", "my-extension").is_ok());

		assert!(Validate_Field("version", "1.2.3-beta+build").is_ok());

		assert!(Validate_Field("name", "").is_err());

		assert!(Validate_Field("name", "..").is_err());

		assert!(Validate_Field("name", "../evil").is_err());

		assert!(Validate_Field("name", "a/b").is_err());

		assert!(Validate_Field("name", "a\\b").is_err());

		assert!(Validate_Field("name", "a:b").is_err());

		assert!(Validate_Field("name", "trailing.").is_err());
	}

	/// Signature verification is an explicit unsupported exit for an existing
	/// VSIX and a missing-source error otherwise.
	#[test]
	fn signature_verification_is_explicitly_unsupported() {
		let Existing = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

		assert!(matches!(
			Verify_Signature(Existing),
			Err(InstallError::SignatureUnsupported(_))
		));

		let Missing = Existing.join("land-test-missing.vsix");

		assert!(matches!(
			Verify_Signature(&Missing),
			Err(InstallError::SourceMissing(_))
		));
	}
}
