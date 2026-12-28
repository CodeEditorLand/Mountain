//! # LibraryMountain::ExtensionManagement::Scanner::Scan::Directory::ScanDirectoryForExtensions: ScanDirectoryForExtensions

/// Scans a single directory for valid extensions.
/// Iterates through the directory looking for subdirectories that contain a
/// `package.json`, resolves NLS placeholders when a bundle exists, classifies
/// the extension as built-in or user-scope, and parses it into an
/// `ExtensionDescriptionStateDTO`.
///
/// # Errors
///
/// Currently always returns `Ok`; unreadable directories and invalid manifests
/// are skipped with a warning. `ReadDirectory` failures are swallowed into an
/// empty result.
pub async fn Fn(
	ApplicationHandle:tauri::AppHandle,

	DirectoryPath:PathBuf,
) -> Result<Vec<ExtensionDescriptionStateDTO>, Error_Common::Enum> {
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

	let TopLevelEntries = match RunTime
		.Run(ReadDirectory(DirectoryPath.clone()))
		.await
	{
		Ok(Entries) => Entries,

		Err(Error) => {
			// The runtime read runs through `PathSecurity` and the Echo
			// scheduler. A permission rejection (for example a packaged
			// built-in root missing from the trusted bundle table) or an
			// unavailable runtime must not silently turn a real extension root
			// into zero extensions: log it and read the configured Land-owned
			// scan root directly.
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
		if FileType == Type::Enum::Directory {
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

			let PackageJSONContent = match RunTime
				.Run(ReadFile(PackageJSONPath.clone()))
				.await
			{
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
					let mut ManifestValue:Value =
						match serde_json::from_slice::<Value>(
							&PackageJSONContent,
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

					// Only report "no bundle" when the manifest
					// actually contains `%placeholder%` strings that need
					// substitution. Many shipped extensions
					// (js-debug-companion,
					// js-profile-table) publish English-only manifests with no
					// placeholders - surfacing a warning there is misleading
					// because the UI renders correctly with the raw fields.

					match LoadNLSBundle::Fn(
						&RunTime,
						&PotentialExtensionPath,
						ManifestContainsNLSPlaceholders::Fn(&ManifestValue),
					)
					.await
					{
						Some(NLSMap) => {
							let mut Replaced = 0u32;

							let mut Unresolved = 0u32;

							ResolveNLSPlaceholdersInner::Fn(
								&mut ManifestValue,
								&NLSMap,
								&mut Replaced,
								&mut Unresolved,
							);

							dev_log!(
								"nls",
								"[LandFix:NLS] {} → {} replaced, {} \
								 unresolved placeholders",
								PotentialExtensionPath.display(),
								Replaced,
								Unresolved
							);
						},

						None => {},
					}

					// VS Code stamps installation metadata into package.json
					// under `__metadata` (`targetPlatform`,
					// `installedTimestamp`, `size`). Capture the platform
					// before serde consumes the manifest value.
					let Embedded_Platform =
						Platform_From_Manifest::Fn(&ManifestValue);

					match serde_json::from_value::<ExtensionDescriptionStateDTO>(
						ManifestValue,
					) {
						Ok(mut Description) => {
							// Augment the description with its location on
							// disk: the canonical DTO form is a `file://` URL
							// string without a trailing slash, matching
							// `LoadFromCache` and `VSIXInstaller`.
							Description.ExtensionLocation = Value::String(
								crate::VSCode::base::common::uri::URI::file::URL::Fn(
									&PotentialExtensionPath,
								),
							);

							// Construct identifier from publisher.name if not
							// set
							if Description.Identifier == Value::Null
								|| Description.Identifier
									== Value::Object(Default::default())
							{
								let ID = if Description.Publisher.is_empty() {
									Description.Name.clone()
								} else {
									format!(
										"{}.{}",
										Description.Publisher, Description.Name
									)
								};

								Description.Identifier =
									serde_json::json!({ "value": ID });
							}

							// Classify the extension by the scan path it came
							// from.
							// Built-in extensions ship in the Mountain/Sky/VS
							// Code bundle; user
							// extensions live under
							// `~/.fiddee/extensions` (written by
							// `VSIXInstaller::InstallVSIX`). Hardcoding `true`
							// here (the previous behaviour) made every VSIX
							// install appear under **Built-in** in the
							// Extensions sidebar and left `@installed` empty
							// because the default query filters for User-scope
							// extensions only.
							Description.IsBuiltin = !IsUserPath;

							// A platform-specific install uses VS Code's
							// `<publisher>.<name>-<version>-<targetPlatform>`
							// folder name (e.g. `foo.bar-1.2.3-win32-x64`). The
							// manifest `__metadata` wins when present; the
							// folder suffix is the fallback for VSIX payloads
							// that do not carry the stamped metadata.
							let Folder_Platform = Platform_From_Folder::Fn(
								&EntryName,
								&Description,
							);

							Description.TargetPlatform =
								Embedded_Platform.or(Folder_Platform);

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
						},

						Err(error) => {
							parse_failures += 1;

							dev_log!(
								"extensions",
								"warn: [ExtensionScanner] Failed to parse \
								 package.json for extension at '{}': {}",
								PotentialExtensionPath.display(),
								error
							);

							dev_log!(
								"ext-scan",
								"[ExtScan] skip path={} reason=parse-failure \
								 err={}",
								PotentialExtensionPath.display(),
								error
							);
						},
					}
			}
		}
	}

	// Overlay persisted metadata (`pinned`, `preRelease`, scopes,
	// `installedTimestamp`, ...) once from one metadata-file read so a rescan
	// does not lose the user's extension metadata.
	let Persisted =
		crate::ExtensionManagement::Enablement::Metadata::Record::All::Fn();

	for Description in &mut FoundExtensions {
		crate::ExtensionManagement::Enablement::Metadata::Overlay::Apply_With::Fn(
			Description,

			&Persisted,
		);
	}

	// Deterministic result: one entry per identifier (case-insensitive), the
	// highest version winning, sorted by identifier. `read_dir` order is
	// filesystem-dependent and two installed versions of one extension would
	// otherwise overwrite each other in an arbitrary order.
	let mut By_Identifier:std::collections::BTreeMap<
		String,
		ExtensionDescriptionStateDTO,
	> = std::collections::BTreeMap::new();

	let mut duplicate_versions = 0usize;

	for Description in FoundExtensions {
		let Key = Identifier_Of::Fn(&Description).to_lowercase();

		let Should_Replace = match By_Identifier.get(&Key) {
			Some(Existing) => {
				duplicate_versions += 1;

				crate::ExtensionManagement::Gallery::Platform::Version::Compare_Version::Fn(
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

/// Reads a configured extension root directly from disk. Used only as a
/// fallback when the runtime effect path cannot read the Land-owned scan root.
async fn ReadDirectoryFromDisk(
	DirectoryPath:&std::path::Path,
) -> std::io::Result<Vec<(String, Type::Enum)>> {
	let mut Reader = tokio::fs::read_dir(DirectoryPath).await?;

	let mut Entries = Vec::new();

	while let Some(Entry) = Reader.next_entry().await? {
		let FileType = match Entry.file_type().await {
			Ok(FileType) => {
				if FileType.is_symlink() {
					Type::Enum::SymbolicLink
				} else if FileType.is_dir() {
					Type::Enum::Directory
				} else if FileType.is_file() {
					Type::Enum::File
				} else {
					Type::Enum::Unknown
				}
			},

			Err(_) => Type::Enum::Unknown,
		};

		Entries.push((
			Entry.file_name().to_string_lossy().into_owned(),
			FileType,
		));
	}

	Entries.sort_by(|A, B| A.0.cmp(&B.0));

	Ok(Entries)
}

use std::{cmp::Ordering, path::PathBuf, sync::Arc};

use Common::{
	Effect::RunTime::Trait as _,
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
		DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
		State::ApplicationState::Struct as ApplicationState,
	},
	Environment::Utility,
	ExtensionManagement::Scanner::{
		NLS::{
			LoadNLSBundle,
			ManifestContainsNLSPlaceholders,
			ResolveNLSPlaceholdersInner,
		},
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
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
