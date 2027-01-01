//! # LibraryMountain::ExtensionManagement::Scanner::Scan::Directory::ScanDirectoryForExtensions: ScanDirectoryForExtensions

/// Scans a single directory for valid extensions.
/// Iterates through the directory looking for subdirectories that contain a
/// `package.json`, resolves NLS placeholders when a bundle exists, classifies
/// the extension as built-in or user-scope, projects it into an
/// `ExtensionDescriptionStateDTO` from one `Hosted::ExtensionManifest`
/// snapshot and overlays the caller's persisted enablement metadata snapshot.
///
/// # Errors
///
/// Currently always returns `Ok`; unreadable directories and manifests whose
/// JSON cannot be parsed are skipped with a warning, while a parsed manifest
/// is normalised through `Hosted::ExtensionManifest::Parse`. `ReadDirectory`
/// failures are swallowed into an empty result.
pub async fn Fn(
	ApplicationHandle:tauri::AppHandle,

	DirectoryPath:PathBuf,

	Persisted:&Map<String, Value>,
) -> Result<Vec<ExtensionDescriptionStateDTO>, Error_Common::ErrorCommon> {

	// Decide up-front whether this scan path contributes built-ins or user
	// extensions. Built-ins are ones shipped inside the Mountain/Sky/VS Code
	// bundle; the `~/.fiddee/extensions` root is user-space.
	let IsUserPath = IsUserExtensionScanPath::Fn(&DirectoryPath);

	let RunTime =
		ApplicationHandle.state::<Arc<ApplicationRunTime>>().inner().clone();

	let mut FoundExtensions = Vec::new();

	// Distinguish "directory does not exist" (first-run, no user extensions
	// installed yet - perfectly normal) from a real I/O failure. Only the
	// latter deserves a `warn:` prefix; the former is debug-level noise.
	match DirectoryPath.try_exists() {
		Ok(false) => {
			dev_log!(
				"extensions",

				"[ExtensionScanner] Extension path '{}' does not exist, \
				 skipping (no extensions installed here)",
				DirectoryPath.display()
			);

			return Ok(Vec::new());
		},

		Err(error) => {
			dev_log!(
				"extensions",

				"[ExtensionScanner] Could not stat extension path '{}': {} - \
				 skipping",
				DirectoryPath.display(),

				error
			);

			return Ok(Vec::new());
		},

		Ok(true) => {},
	}

	let TopLevelEntries =
		match RunTime.Run(ReadDirectory(DirectoryPath.clone())).await {
			Ok(Entries) => Entries,

			Err(Error) => {
				// The runtime read runs through `PathSecurity` and the Echo
				// scheduler. A permission rejection (for example a packaged
				// built-in root missing from the trusted bundle table) or an
				// unavailable runtime must not silently turn a real extension
				// root into zero extensions: log it and read the configured
				// Land-owned scan root directly.
				dev_log!(
					"extensions",

					"warn: [ExtensionScanner] Runtime read of directory '{}' \
				 failed ({}); falling back to std::fs",
					DirectoryPath.display(),

					Error
				);

				match ReadDirectoryFromDisk(&DirectoryPath).await {
					Ok(Entries) => Entries,

					Err(FallbackError) => {
						dev_log!(
							"extensions",

							"warn: [ExtensionScanner] Could not read directory \
						 '{}': {} - skipping",
							DirectoryPath.display(),

							FallbackError
						);

						return Ok(Vec::new());
					},
				}
			},
		};

	dev_log!(
		"extensions",

		"[ExtensionScanner] Directory '{}' contains {} top-level entries",

		DirectoryPath.display(),

		TopLevelEntries.len()
	);

	let mut parse_failures = 0usize;

	let mut missing_package_json = 0usize;

	let mut denied_directory_count = 0usize;

	let mut test_extension_skips = 0usize;

	let AllowTestExtensions = IncludeTestExtensions::Fn();

	for (EntryName, FileType) in TopLevelEntries {
		if FileType == Type::ContractDTOEnum::Directory {
			// Skip scanner traversal into directories that are build
			// output / shared deps, not extensions.
			if IsDeniedDirectory::Fn(&EntryName) {
				denied_directory_count += 1;

				continue;
			}

			// Hidden directories are never extension payloads: the installer's
			// staging/backup siblings start with `.`, as do `.git` and
			// `.vscode-test`.
			if EntryName.starts_with('.') {
				denied_directory_count += 1;

				continue;
			}

			if !AllowTestExtensions && IsTestOnlyExtension::Fn(&EntryName) {
				test_extension_skips += 1;

				continue;
			}

			let PotentialExtensionPath = DirectoryPath.join(&EntryName);

			let PackageJSONPath = PotentialExtensionPath.join("package.json");

			// Per-candidate-directory probe, fires for every top-level
			// entry the scanner inspects (203 lines per session). The
			// accepted / rejected disposition is already covered by the
			// `ext-scan` tag below.
			dev_log!(
				"ext-scan-verbose",

				"[ExtensionScanner] Checking for package.json in: {}",

				PotentialExtensionPath.display()
			);

			let PackageJSONContent =
				match RunTime.Run(ReadFile(PackageJSONPath.clone())).await {
					Ok(Content) => Some(Content),

					Err(Error) => {
						dev_log!(
							"extensions",

							"warn: [ExtensionScanner] Runtime read of package.json \
						 at '{}' failed ({}); falling back to std::fs",
							PackageJSONPath.display(),

							Error
						);

						match tokio::fs::read(&PackageJSONPath).await {
							Ok(Content) => Some(Content),

							Err(FallbackError) => {
								missing_package_json += 1;

								dev_log!(
									"extensions",

									"warn: [ExtensionScanner] Could not read \
								 package.json at '{}': {}",
									PackageJSONPath.display(),

									FallbackError
								);

								dev_log!(
									"ext-scan",

									"[ExtScan] skip path={} \
								 reason=no-package-json err={}",
									PotentialExtensionPath.display(),

									FallbackError
								);

								None
							},
						}
					},
				};

			if let Some(PackageJSONContent) = PackageJSONContent {
				// Parse to a dynamic JSON value first so we can resolve
				// VS Code NLS placeholders (`%key%` strings referencing
				// `package.nls.json` entries) across every typed field.
				// Without this the UI renders literal `%command.clone%`,
				// `%displayName%`, etc. in the Command Palette and menus.
				let mut ManifestValue:Value = match serde_json::from_slice::<
					Value,

				>(
					&PackageJSONContent
				) {
					Ok(v) => v,

					Err(error) => {
						parse_failures += 1;

						dev_log!(
							"extensions",

							"warn: [ExtensionScanner] Failed to parse \
									 package.json at '{}': {}",
							PotentialExtensionPath.display(),

							error
						);

						continue;
					},
				};

				// One shared resolver owns the generated-bundle default rows,
				// the installed `package.nls*.json` fallback/overlay reads and
				// the `%placeholder%` substitution: built-ins covered by the
				// generated bundle table no longer read their installed default
				// bundle, while user extensions and pinned built-ins without a
				// generated bundle keep reading their installed bundles.
				NLS::Resolve_Manifest(
					&RunTime,

					&PotentialExtensionPath,

					&EntryName,

					!IsUserPath,

					&mut ManifestValue,
				)
				.await;

				// One shared parser/normalizer owns identity, entries, declared
				// and implicit activation events and the typed contribution
				// rows; the DTO is projected from that single snapshot instead
				// of deserialising the raw manifest a second time. The
				// scanner only adds location, built-in classification and
				// target platform.
				let Description = Describe(
					&EntryName,

					&PotentialExtensionPath,

					&ManifestValue,

					IsUserPath,
				);

				// Boot-time exec-bit heal for user-scope
				// extensions. Runs only
				// against `~/.fiddee/extensions/<id>/` (built-in
				// trees ship with correct modes from the bundle).
				// Walks
				// `bin/`, `server/`, `tools/`, etc., promotes 0o644
				// → 0o755 on files
				// matching ELF / Mach-O / shebang magic.
				// One-shot per boot - cheap (a couple stat +
				// read(4) calls
				// per file in those directories), and recovers
				// extensions
				// installed before the in-extractor exec-bit fix
				// landed
				// without forcing the user to reinstall.
				#[cfg(unix)]
				if IsUserPath {
					crate::ExtensionManagement::VSIXInstaller::Install::HealExecutableBits::Fn(&PotentialExtensionPath);
				}

				dev_log!(
					"ext-scan",

					"[ExtScan] accept path={} is_user={} \
						 is_builtin={} id={}",
					PotentialExtensionPath.display(),

					IsUserPath,

					Description.IsBuiltin,

					M!(Description.Identifier
							|> Key("value")
							|> Texted
							|> Or("<unknown>"))
				);

				FoundExtensions.push(Description);
			}
		}
	}

	// Overlay the caller's persisted metadata snapshot (`pinned`, `preRelease`,
	// scopes, `installedTimestamp`, ...): the scan pass reads the store once
	// for every root instead of re-opening and re-parsing it per directory.
	for Description in &mut FoundExtensions {
		crate::ExtensionManagement::Enablement::Metadata::Overlay::Apply_With::Fn(
			Description,

			Persisted,
		);
	}

	// Deterministic result: one entry per identifier (case-insensitive), the
	// highest version winning, sorted by identifier. `read_dir` order is
	// filesystem-dependent and two installed versions of one extension would
	// otherwise overwrite each other in an arbitrary order.
	let mut By_Identifier:BBTreeMap<
		String,

		ExtensionDescriptionStateDTO,

	> = BBTreeMap::new();

	let mut duplicate_versions = 0usize;

	for Description in FoundExtensions {
		let Key = Identifier_Of::Fn(&Description).to_lowercase();

		let Should_Replace = match By_Identifier.get(&Key) {
			Some(Existing) => {
				duplicate_versions += 1;

				Hosted::ExtensionCompatibility::Compare_Version(
					&Description.Version,

					&Existing.Version,
				) == Ordering::Greater
			},

			None => true,
		};

		if Should_Replace {
			By_Identifier.insert(Key, Description);
		}
	}

	let FoundExtensions:Vec<ExtensionDescriptionStateDTO> =
		By_Identifier.into_values().collect();

	dev_log!(
		"extensions",

		"[ExtensionScanner] Directory '{}' scan done: {} kept, {} \
		 duplicate-version(s) dropped, {} parse-failures, {} missing \
		 package.json, {} denied-dirs, {} test-extensions-skipped (Test={})",
		DirectoryPath.display(),

		FoundExtensions.len(),

		duplicate_versions,

		parse_failures,

		missing_package_json,

		denied_directory_count,

		test_extension_skips,

		AllowTestExtensions,
	);

	Ok(FoundExtensions)
}

/// Projects one NLS-resolved manifest value into a scanned description.
///
/// The shared `Hosted::ExtensionManifest::Parse` snapshot owns every
/// manifest-derived field (identity, entries, engines, enabled API proposals,
/// normalized activation events, raw and normalized contribution rows, and
/// passthrough metadata); the scanner only adds the location on disk, the
/// built-in classification and the target platform from `__metadata` or the
/// folder suffix. The raw manifest value is never deserialised straight into
/// the DTO a second time.
pub(in crate::ExtensionManagement::Scanner) fn Describe(
	EntryName:&str,

	ExtensionPath:&std::path::Path,

	ManifestValue:&Value,

	IsUserPath:bool,
) -> ExtensionDescriptionStateDTO {

	// VS Code stamps installation metadata into package.json under
	// `__metadata` (`targetPlatform`, `installedTimestamp`, `size`). Capture
	// the platform before the manifest is projected.
	let Embedded_Platform = Platform_From_Manifest::Fn(ManifestValue);

	let Parsed = Hosted::ExtensionManifest::Parse(EntryName, ManifestValue);

	let mut Description =
		ExtensionDescriptionStateDTO::ProjectManifest(&Parsed);

	// Augment the description with its location on disk: the canonical DTO
	// form is a `file://` URL string without a trailing slash, matching
	// `LoadFromCache` and `VSIXInstaller`.
	Description.ExtensionLocation = Value::String(
		crate::VSCode::base::common::uri::URI::file::URL::Fn(ExtensionPath),
	);

	// Classify the extension by the scan path it came from.
	// Built-in extensions ship in the Mountain/Sky/VS Code bundle; user
	// extensions live under `~/.fiddee/extensions` (written by
	// `VSIXInstaller::InstallVSIX`). Hardcoding `true` here (the previous
	// behaviour) made every VSIX install appear under **Built-in** in the
	// Extensions sidebar and left `@installed` empty because the default
	// query filters for User-scope extensions only.
	Description.IsBuiltin = !IsUserPath;

	// A platform-specific install uses VS Code's
	// `<publisher>.<name>-<version>-<targetPlatform>` folder name (e.g.
	// `foo.bar-1.2.3-win32-x64`). The manifest `__metadata` wins when
	// present; the folder suffix is the fallback for VSIX payloads that do
	// not carry the stamped metadata.
	let Folder_Platform = Platform_From_Folder::Fn(EntryName, &Description);

	Description.TargetPlatform = Embedded_Platform.or(Folder_Platform);

	Description
}

/// Reads a configured extension root directly from disk. Used only as a
/// fallback when the runtime effect path cannot read the Land-owned scan root.
async fn ReadDirectoryFromDisk(
	DirectoryPath:&std::path::Path,
) -> std::io::Result<Vec<(String, Type::ContractDTOEnum)>> {

	let mut Reader = tokio::fs::read_dir(DirectoryPath).await?;

	let mut Entries = Vec::new();

	while let Some(Entry) = Reader.next_entry().await? {
		let FileType = match Entry.file_type().await {
			Ok(FileType) => {
				if FileType.is_symlink() {
					Type::ContractDTOEnum::SymbolicLink
				} else if FileType.is_dir() {
					Type::ContractDTOEnum::Directory
				} else if FileType.is_file() {
					Type::ContractDTOEnum::File
				} else {
					Type::ContractDTOEnum::Unknown
				}
			},

			Err(_) => Type::ContractDTOEnum::Unknown,
		};

		Entries
			.push((Entry.file_name().to_string_lossy().into_owned(), FileType));
	}

	Entries.sort_by(|A, B| A.0.cmp(&B.0));

	Ok(Entries)
}

use std::{cmp::Ordering, path::PathBuf, sync::Arc};

use Common::{
	Effect::RunTime::EffectRunTime as _,
	Error::Common as Error_Common,
	FileSystem::{
		DTO::Type,
		ReadDirectory::Fn as ReadDirectory,
		ReadFile::Fn as ReadFile,
	},
	Probe::ExtensionScan,
};

use futures::future::join_all;

use serde_json::{Map, Value};

use tauri::Manager;

use crate::{
	ApplicationState::{
		DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
		State::ApplicationState::StateApplicationState as ApplicationState,
	},
	Environment::Utility,
	ExtensionManagement::Scanner::{
		NLS,
		Scan::{
			Directory::IsUserExtensionScanPath,
			Platform::{
				Identifier_Of,
				Platform_From_Folder,
				Platform_From_Manifest,
			},
			Policy::{
				IncludeTestExtensions,
				IsDeniedDirectory,
				IsTestOnlyExtension,
			},
		},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};

use bbtree::unsync::BBTreeMap;
