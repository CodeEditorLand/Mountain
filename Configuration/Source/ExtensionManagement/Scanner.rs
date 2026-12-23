//! # LibraryMountain::ExtensionManagement::Scanner: extension discovery
//!
//! ## Contract
//!
//! - `ScanDirectoryForExtensions(<ApplicationHandle>, <DirectoryPath>) ->
//!   Result<Vec<ExtensionDescriptionStateDTO>, Error_Common::Enum>`: scans
//!   subdirectories for `package.json`, resolves NLS placeholders from
//!   `package.nls.json` overlaid with `package.nls.<locale>.json` for the
//!   current display locale(s), stamps `ExtensionLocation` and `Identifier`,
//!   sets `IsBuiltin = !IsUserExtensionScanPath`, persists `TargetPlatform`
//!   from the manifest's `__metadata.targetPlatform` or the
//!   `<id>-<version>-<platform>` folder suffix, overlays persisted extension
//!   metadata (`pinned`, `preRelease`, ...), heals user-path executable bits on
//!   Unix, and skips denied/test-only directories.
//! - `IsUserExtensionScanPath(<DirectoryPath>) -> bool`: true only for a
//!   `Lodge` override, `<FiddeeRoot>/extensions` or legacy
//!   `~/.land/extensions`.
//! - `CollectDefaultConfigurations(<State>) -> Result<Value,
//!   Error_Common::Enum>`: merges every scanned extension's
//!   `contributes.configuration.properties` defaults into one map, flattening
//!   nested `properties` to dotted paths.
//! - `MUST` return one entry per case-insensitive identifier, keeping the
//!   highest version when a directory holds two versions of one extension, and
//!   sort the result by identifier (mechanism: `BTreeMap` +
//!   `Gallery::Compare_Version`).
//! - Refuses a missing directory, stat/read failure or invalid manifest by
//!   skipping with a warning (mechanism: `Result`/`match`), and a circular
//!   configuration reference with `Error_Common::Enum::Unknown` (mechanism:
//!   `Result` from `ProcessConfigurationProperties`).
//!
//! ## Limits
//!
//! - Never returns `Err` for a missing directory, stat failure or read failure;
//!   it returns `Ok(Vec::new())`.
//! - NLS resolution is best-effort; unresolved placeholders stay literal.
//!   Locale bundles are tried from `VSCODE_NLS_CONFIG.locale`, `VSLANG`,
//!   `LC_ALL`, `LC_MESSAGES` and `LANG` (English is the default bundle).
//! - Later extensions overwrite earlier defaults for the same dotted key.
//! - Denies the top-level directory names in
//!   `Common::Probe::ExtensionScan::DenyList`, hidden dot-directories (staging
//!   and backup leftovers from an interrupted install), and the test-only
//!   extensions in `Common::Probe::ExtensionScan::TestOnlyExtensions` unless
//!   the `Test` switch is enabled (`1` or `true`).
//! - Reads the `Test` and `Lodge` environment keys and the `extensions` /
//!   `.land` path segments from `Common::Probe::ExtensionScan`, never re-lists.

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
		DTO::ExtensionDescriptionStateDTO::ExtensionDescriptionStateDTO,
		State::ApplicationState::ApplicationState,
	},
	Environment::Utility,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Returns true when the `Test` environment variable enables test-only
/// extensions (`1` or `true`).
fn IncludeTestExtensions() -> bool {
	ExtensionScan::IsEnabled(ExtensionScan::TestEnvKey)
}

/// Returns true when a top-level directory name is in the scan deny list.
fn IsDeniedDirectory(Name:&str) -> bool {
	ExtensionScan::DenyList.iter().any(|Denied| *Denied == Name)
}

/// Returns true when an extension directory name is a test-only extension.
fn IsTestOnlyExtension(Name:&str) -> bool {
	ExtensionScan::TestOnlyExtensions.iter().any(|TestOnly| *TestOnly == Name)
}

/// Return `true` if the given scan path represents a user-writable extension
/// directory (i.e. where `extensions:install` drops VSIX payloads), not a
/// bundled "built-in" path that ships with the app.
/// VS Code's sidebar categorises installed extensions by `IsBuiltin`:
/// `true` appears under **Built-in**, `false` under **Installed**
/// (accessible via `@installed`). Previously this classifier was
/// hardcoded to `true` for every scan path, so user-installed VSIXes
/// showed up under Built-in and `@installed` was empty.
/// The canonical user extension root on macOS/Linux is `~/.fcd/extensions`
/// (VS Code's equivalent is `~/.vscode/extensions`). We also honour a
/// `Lodge` override in case callers remap it.
/// Everything else - the Mountain build's own `Resources/extensions`,
/// Sky's `Static/Application/extensions`, the VS Code submodule's
/// `Dependency/.../extensions` - is treated as built-in.
pub(crate) fn IsUserExtensionScanPath(DirectoryPath:&std::path::Path) -> bool {
	let Normalised = M!(Take_Ok_Or(
		DirectoryPath.canonicalize(),
		Canonical,
		_,
		DirectoryPath.to_path_buf()
	));

	// `${Lodge}` explicit override takes priority.
	match std::env::var(ExtensionScan::LodgeEnvKey) {
		Ok(Override) => {
			if !Override.is_empty() {
				let OverridePath = std::path::PathBuf::from(&Override);

				let OverridePath =
					OverridePath.canonicalize().unwrap_or(OverridePath);

				if Normalised == OverridePath {
					return true;
				}
			}
		},

		Err(_) => {},
	}

	// `${HOME}/.fcd/extensions` is the default user-scope root - used by
	// `VSIXInstaller::InstallVSIX` for local VSIX drops and by the scan
	// path list in `ScanPathConfigure`. Resolved through the
	// `Utilities::FiddeeRoot` atom so the dotfile name lives in one place.

	// Canonicalise the root too: `Normalised` came from `canonicalize()`, which
	// on Windows returns a `\\?\C:\...` verbatim path; comparing it against a
	// plain `C:\...` root never matched and misclassified user extensions as
	// built-in.
	let UserRoot = crate::IPC::WindServiceHandlers::Utilities::FiddeeRoot::Fn()
		.join(ExtensionScan::ExtensionsDirectoryName);

	let UserRoot = UserRoot.canonicalize().unwrap_or(UserRoot);

	if Normalised == UserRoot {
		return true;
	}

	// Legacy `${HOME}/.land/extensions`. Pre-FIDDEE installs landed here
	// (Roo Code, GitLens, rust-analyzer, etc.). `ScanPathConfigure` adds
	// this directory to the scan-path registry, but without the
	// matching classifier entry every extension found there got tagged
	// `IsBuiltin=true` and hid under "Built-in" in the sidebar - and the
	// `extensions:scanUserExtensions` IPC returned 0 entries. Treat it as
	// a user-scope root so the classifier matches the scan-path config.
	match dirs::home_dir() {
		Some(Home) => {
			let LegacyRoot = Home
				.join(ExtensionScan::LegacyUserRoot)
				.join(ExtensionScan::ExtensionsDirectoryName);

			let LegacyRoot = LegacyRoot.canonicalize().unwrap_or(LegacyRoot);

			if Normalised == LegacyRoot {
				return true;
			}
		},

		None => {},
	}

	false
}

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
pub async fn ScanDirectoryForExtensions(
	ApplicationHandle:tauri::AppHandle,

	DirectoryPath:PathBuf,
) -> Result<Vec<ExtensionDescriptionStateDTO>, Error_Common::Enum> {
	// Decide up-front whether this scan path contributes built-ins or user
	// extensions. Built-ins are ones shipped inside the Mountain/Sky/VS Code
	// bundle; the `~/.fcd/extensions` root is user-space.
	let IsUserPath = IsUserExtensionScanPath(&DirectoryPath);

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

	let TopLevelEntries = M!(Take_Ok_Or(
		RunTime.Run(ReadDirectory(DirectoryPath.clone())).await,
		entries,
		_,
		return Ok(Vec::new())
	));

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

	let AllowTestExtensions = IncludeTestExtensions();

	for (EntryName, FileType) in TopLevelEntries {
		if FileType == Type::Enum::Directory {
			// Skip scanner traversal into directories that are build
			// output / shared deps, not extensions.
			if IsDeniedDirectory(&EntryName) {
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

			if !AllowTestExtensions && IsTestOnlyExtension(&EntryName) {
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

			match RunTime.Run(ReadFile(PackageJSONPath.clone())).await {
				Ok(PackageJSONContent) => {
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

					match LoadNLSBundle(
						&RunTime,
						&PotentialExtensionPath,
						ManifestContainsNLSPlaceholders(&ManifestValue),
					)
					.await
					{
						Some(NLSMap) => {
							let mut Replaced = 0u32;

							let mut Unresolved = 0u32;

							ResolveNLSPlaceholdersInner(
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
						Platform_From_Manifest(&ManifestValue);

					match serde_json::from_value::<ExtensionDescriptionStateDTO>(
						ManifestValue,
					) {
						Ok(mut Description) => {
							// Augment the description with its location on
							// disk: the canonical DTO form is a `file://` URL
							// string without a trailing slash, matching
							// `LoadFromCache` and `VSIXInstaller`.
							Description.ExtensionLocation = Value::String(
								crate::VSCode::base::common::uri::URI::file::URL(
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
							// `~/.fcd/extensions` (written by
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
							let Folder_Platform =
								Platform_From_Folder(&EntryName, &Description);

							Description.TargetPlatform =
								Embedded_Platform.or(Folder_Platform);

							// Boot-time exec-bit heal for user-scope
							// extensions. Runs only
							// against `~/.fcd/extensions/<id>/` (built-in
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
								crate::ExtensionManagement::VSIXInstaller::HealExecutableBits(&PotentialExtensionPath);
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
				},

				Err(error) => {
					missing_package_json += 1;

					dev_log!(
						"extensions",
						"warn: [ExtensionScanner] Could not read package.json \
						 at '{}': {}",
						PackageJSONPath.display(),
						error
					);

					dev_log!(
						"ext-scan",
						"[ExtScan] skip path={} reason=no-package-json err={}",
						PotentialExtensionPath.display(),
						error
					);
				},
			}
		}
	}

	// Overlay persisted metadata (`pinned`, `preRelease`, scopes,
	// `installedTimestamp`, ...) once from one metadata-file read so a rescan
	// does not lose the user's extension metadata.
	let Persisted = crate::ExtensionManagement::Enablement::Metadata::All();

	for Description in &mut FoundExtensions {
		crate::ExtensionManagement::Enablement::Metadata::Apply_With(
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
		let Key = Identifier_Of(&Description).to_lowercase();

		let Should_Replace = match By_Identifier.get(&Key) {
			Some(Existing) => {
				duplicate_versions += 1;

				crate::ExtensionManagement::Gallery::Compare_Version(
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

/// The canonical identifier string for one scanned description:
/// `identifier.value` when present, else `publisher.name`, else `name`.
fn Identifier_Of(Description:&ExtensionDescriptionStateDTO) -> String {
	Description
		.Identifier
		.get("value")
		.and_then(Value::as_str)
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.unwrap_or_else(|| {
			if Description.Publisher.is_empty() {
				Description.Name.clone()
			} else {
				format!("{}.{}", Description.Publisher, Description.Name)
			}
		})
}

/// Normalises one target-platform string to VS Code's lowercase spelling;
/// `universal`, `undefined`, `unknown` and unsafe values are treated as
/// universal (`None`).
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

/// The platform stamped into a manifest's `__metadata.targetPlatform`, when
/// present and concrete.
fn Platform_From_Manifest(Manifest:&Value) -> Option<String> {
	Manifest
		.get("__metadata")
		.and_then(|Metadata| Metadata.get("targetPlatform"))
		.and_then(Value::as_str)
		.and_then(Normalise_Platform)
}

/// The platform encoded in an extension folder name
/// (`<publisher>.<name>-<version>-<platform>`), when the folder carries one.
fn Platform_From_Folder(
	FolderName:&str,

	Description:&ExtensionDescriptionStateDTO,
) -> Option<String> {
	let Identifier = Identifier_Of(Description);

	if Identifier.is_empty() || Description.Version.is_empty() {
		return None;
	}

	let Prefix = format!("{}-{}-", Identifier, Description.Version);

	if FolderName.len() <= Prefix.len() {
		return None;
	}

	let Head = FolderName.get(..Prefix.len())?;

	if !Head.eq_ignore_ascii_case(&Prefix) {
		return None;
	}

	Normalise_Platform(FolderName.get(Prefix.len()..)?)
}

/// Walk a manifest value and return true as soon as any `%placeholder%` string
/// is encountered. Used to decide whether a missing `package.nls.json` bundle
/// is a real problem or a shipped-as-English extension.
fn ManifestContainsNLSPlaceholders(Value:&Value) -> bool {
	match Value {
		serde_json::Value::String(Text) => {
			Text.len() >= 2
				&& Text.starts_with('%')
				&& Text.ends_with('%')
				&& !Text[1..Text.len() - 1].contains('%')
		},

		serde_json::Value::Array(Items) => {
			Items.iter().any(ManifestContainsNLSPlaceholders)
		},

		serde_json::Value::Object(Object) => {
			Object.values().any(ManifestContainsNLSPlaceholders)
		},

		_ => false,
	}
}

/// The display locales to try for `package.nls.<locale>.json`, most specific
/// first: `VSCODE_NLS_CONFIG.locale`, then `VSLANG`, `LC_ALL`, `LC_MESSAGES`
/// and `LANG`. English is skipped because `package.nls.json` is the English
/// default.
fn Preferred_Locales() -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	let mut Push = |Raw:&str| {
		let Normalized = Raw
			.trim()
			.trim_end_matches(".UTF-8")
			.trim_end_matches(".utf-8")
			.to_lowercase()
			.replace('_', "-");

		let Locale = Normalized.split('.').next().unwrap_or("").to_string();

		if Locale.is_empty()
			|| Locale == "c"
			|| Locale == "posix"
			|| Locale == "en"
			|| Locale.starts_with("en-")
		{
			return;
		}

		if !Out.contains(&Locale) {
			Out.push(Locale.clone());
		}

		if let Some((Language, _)) = Locale.split_once('-') {
			let Language = Language.to_string();

			if !Language.is_empty() && !Out.contains(&Language) {
				Out.push(Language);
			}
		}
	};

	if let Ok(Config) = std::env::var("VSCODE_NLS_CONFIG") {
		if let Ok(Parsed) = serde_json::from_str::<Value>(&Config) {
			if let Some(Locale) = Parsed.get("locale").and_then(Value::as_str) {
				Push(Locale);
			}
		}
	}

	for Key in ["VSLANG", "LC_ALL", "LC_MESSAGES", "LANG"] {
		if let Ok(Raw) = std::env::var(Key) {
			Push(&Raw);
		}
	}

	drop(Push);

	Out
}

/// Parse one NLS JSON file into `{key → message}`. Entries can be bare strings
/// or `{message, comment}` objects - only `message` is kept. Returns `None`
/// when the file is absent, unreadable or not a JSON object.
async fn Read_NLS_File(
	RunTime:&Arc<ApplicationRunTime>,

	Path:&PathBuf,
) -> Option<Map<String, Value>> {
	let Content = match RunTime.Run(ReadFile(Path.clone())).await {
		Ok(Bytes) => Bytes,

		Err(_) => {
			return None;
		},
	};

	let Parsed:Value = match serde_json::from_slice(&Content) {
		Ok(Parsed) => Parsed,

		Err(Error) => {
			dev_log!(
				"nls",
				"warn: [LandFix:NLS] failed to parse {}: {}",
				Path.display(),
				Error
			);

			return None;
		},
	};

	let Object = Parsed.as_object()?;

	let mut Resolved = Map::with_capacity(Object.len());

	for (Key, RawValue) in Object {
		let Message = match RawValue.as_str() {
			Some(Text) => Some(Text.to_string()),

			None => {
				RawValue
					.get("message")
					.and_then(Value::as_str)
					.map(str::to_string)
			},
		};

		if let Some(Message) = Message {
			Resolved.insert(Key.clone(), Value::String(Message));
		}
	}

	Some(Resolved)
}

/// Load an extension's NLS bundles into a `{key → string}` map: the English
/// default `package.nls.json` overlaid with any `package.nls.<locale>.json` for
/// the current display locale(s). Returns `None` when no bundle is readable;
/// placeholders stay as-is in that case.
/// The `PlaceholdersNeeded` flag downgrades the "no bundle" warning when the
/// caller already proved the manifest has no `%placeholder%` entries to
/// resolve - in that case the bundle is optional and its absence is benign.
async fn LoadNLSBundle(
	RunTime:&Arc<ApplicationRunTime>,

	ExtensionPath:&PathBuf,

	PlaceholdersNeeded:bool,
) -> Option<Map<String, Value>> {
	let mut Resolved = Map::new();

	let mut Loaded_Any = false;

	let Base_Path = ExtensionPath.join("package.nls.json");

	if let Some(Base) = Read_NLS_File(RunTime, &Base_Path).await {
		Loaded_Any = true;

		for (Key, Value) in Base {
			Resolved.insert(Key, Value);
		}
	}

	// Only pay for locale-bundle probes when the manifest actually needs NLS
	// or a default bundle exists; an English-only manifest with no
	// placeholders cannot be localized.
	if Loaded_Any || PlaceholdersNeeded {
		// Least specific first so a `zh-cn` bundle overrides a generic `zh`.
		for Locale in Preferred_Locales().into_iter().rev() {
			let Localized_Path =
				ExtensionPath.join(format!("package.nls.{Locale}.json"));

			if let Some(Localized) =
				Read_NLS_File(RunTime, &Localized_Path).await
			{
				Loaded_Any = true;

				for (Key, Value) in Localized {
					Resolved.insert(Key, Value);
				}
			}
		}
	}

	if !Loaded_Any {
		if PlaceholdersNeeded {
			dev_log!(
				"nls",
				"[LandFix:NLS] no bundle for {}",
				ExtensionPath.display()
			);
		} else {
			dev_log!(
				"nls",
				"[LandFix:NLS] {} has no placeholders, no bundle needed",
				ExtensionPath.display()
			);
		}

		return None;
	}

	dev_log!(
		"nls",
		"[LandFix:NLS] loaded {} keys for {}",
		Resolved.len(),
		ExtensionPath.display()
	);

	Some(Resolved)
}

/// Internal NLS walker that also counts substitutions made vs. unresolved
/// placeholders it saw, so the outer scanner can log a one-line summary per
/// extension.
fn ResolveNLSPlaceholdersInner(
	Value:&mut Value,

	NLS:&Map<String, Value>,

	Replaced:&mut u32,

	Unresolved:&mut u32,
) {
	match Value {
		serde_json::Value::String(Text) => {
			if Text.len() >= 2 && Text.starts_with('%') && Text.ends_with('%') {
				let Key = &Text[1..Text.len() - 1];

				if !Key.is_empty() && !Key.contains('%') {
					match NLS.get(Key).and_then(|v| v.as_str()) {
						Some(Replacement) => {
							*Text = Replacement.to_string();
							*Replaced += 1;
						},

						None => {
							*Unresolved += 1;
						},
					}
				}
			}
		},

		serde_json::Value::Array(Items) => {
			for Item in Items {
				ResolveNLSPlaceholdersInner(Item, NLS, Replaced, Unresolved);
			}
		},

		serde_json::Value::Object(Map) => {
			for (_, FieldValue) in Map {
				ResolveNLSPlaceholdersInner(
					FieldValue, NLS, Replaced, Unresolved,
				);
			}
		},

		_ => {},
	}
}

/// A helper function to extract default configuration values from all
/// scanned extensions.
///
/// # Errors
///
/// Returns `Error_Common::Enum::Unknown` when a circular configuration
/// reference is detected.
pub fn CollectDefaultConfigurations(
	State:&ApplicationState,
) -> Result<Value, Error_Common::Enum> {
	let mut MergedDefaults = Map::new();

	let mut ScanError = None;

	let _ = State
		.Extension
		.ScannedExtensions
		.ScannedExtensions
		.scan::<String, ()>(.., |_, Extension| {
			match M!(Extension.Contributes.as_ref() |> Objected) {
				Some(contributes) => {
					match M!(
						contributes |> Key("configuration") |> Objected
					) {
						Some(configuration) => {
							match M!(
								configuration |> Key("properties") |> Objected
							) {
								Some(properties) => {
									// NESTED OBJECT HANDLING: Recursively
									// process configuration properties
									match self::ProcessConfigurationProperties(
										&mut MergedDefaults,
										"",
										properties,
										&mut Vec::new(),
									) {
										Err(Error) => {
											ScanError = Some(Error);

											return std::ops::ControlFlow::Break(());
										},

										Ok(_) => {},
									}
								},

								None => {},
							}
						},

						None => {},
					}
				},

				None => {},
			}

			std::ops::ControlFlow::Continue(())
		});

	match ScanError {
		Some(Error) => {
			return Err(Error);
		},

		None => {},
	}

	Ok(Value::Object(MergedDefaults))
}

/// RECURSIVE CONFIGURATION PROCESSING: Handle nested object structures
fn ProcessConfigurationProperties(
	merged_defaults:&mut serde_json::Map<String, Value>,

	current_path:&str,

	properties:&serde_json::Map<String, Value>,

	visited_keys:&mut Vec<String>,
) -> Result<(), Error_Common::Enum> {
	for (key, value) in properties {
		// Build the full path for this property
		let full_path = if current_path.is_empty() {
			key.clone()
		} else {
			format!("{}.{}", current_path, key)
		};

		// Check for circular references
		if visited_keys.contains(&full_path) {
			return Err(Error_Common::Enum::Unknown {
				Description:format!(
					"Circular reference detected in configuration properties: \
					 {}",
					full_path
				),
			});
		}

		visited_keys.push(full_path.clone());

		match value.as_object() {
			Some(prop_details) => {
				// Check if this is a nested object structure
				match M!(prop_details |> Key("properties") |> Objected) {
					Some(nested_properties) => {
						// Recursively process nested properties
						self::ProcessConfigurationProperties(
							merged_defaults,
							&full_path,
							nested_properties,
							visited_keys,
						)?;
					},

					_ => {
						match M!(prop_details |> Key("default")) {
							Some(default_value) => {
								// Handle regular property with default value
								merged_defaults.insert(
									full_path.clone(),
									default_value.clone(),
								);
							},

							_ => {},
						}
					},
				}
			},

			None => {},
		}

		// Remove current key from visited keys
		visited_keys.retain(|k| k != &full_path);
	}

	Ok(())
}
