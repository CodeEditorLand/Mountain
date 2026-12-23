//! # LibraryMountain::ProcessManagement::InitializationData: bootstrap payload builders
//!
//! ## Contract
//!
//! - `ConstructSandboxConfiguration(<ApplicationHandle>, <ApplicationState>) ->
//!   Result<Value, Error_Common::Enum>`: builds the `ISandboxConfiguration`
//!   payload for Sky (host paths, platform/arch mapping, versions,
//!   machine/session ids, user env, storage paths, profiles, product
//!   configuration, `appLanguage` from `GetLanguage`/`locale`, `appUriScheme`
//!   from `ProductUrlProtocol`).
//! - `ConstructExtensionHostInitializationData(<Environment>) -> Result<Value,
//!   Error_Common::Enum>`: builds the `IExtensionHostInitData` payload for
//!   Cocoon (environment URLs, resolved `appLanguage`/`appUriScheme`, enabled
//!   extensions, workspace folders, telemetry ids and version/quality/commit),
//!   including `landConfiguration`; resolves language/URI scheme before return.
//!   The `environment` block seeds `shell` (the `env.shell` terminal-profile
//!   resolution with `SHELL`/`COMSPEC` fallback), `isNewAppInstall` (through
//!   the local `IsNewAppInstallAt` storage-marker helper: `true` until the
//!   profile's `User/globalStorage/storage.json` exists) and `isPortable:
//!   false` so the extension host's `env` namespace no longer falls back to
//!   synthesized defaults. `environment.isNewAppInstall` is distinct from the
//!   extension API `env.isNewAppInstall` surface: vanilla computes that value
//!   from `telemetryInfo.firstSessionDate` (the fixed `FirstSessionDate` seed),
//!   so the `VSCodeAPI/env/isNewAppInstall` tile is `false`.
//! - `ConstructConfigurationInitializationData(<Environment>) -> Value`: builds
//!   the vanilla `IConfigurationInitData` shape (`defaults`, `policy`,
//!   `application`, `userLocal`, `userRemote`, `workspace`, `folders`,
//!   `configurationScopes`) from Mountain's merged configuration plus the user,
//!   workspace and per-folder `settings.json` files, normalizing dotted keys
//!   into the nested tree `ConfigurationModel` expects.
//! - `SendCocoonConfigurationChanged(<Environment>, <Keys>, <Overrides>)`:
//!   sends the full configuration plus vanilla `IConfigurationChange` to
//!   `cocoon-main` as `configuration.changed`; send failures are logged and
//!   swallowed.
//! - `SessionID() -> &'static str`: returns the process-wide session UUID,
//!   generated once on first access.
//! - `FirstSessionDate`: the fixed `2024-01-01T00:00:00.000Z` seed for
//!   `telemetryInfo.firstSessionDate`; vanilla derives the extension API
//!   `env.isNewAppInstall` from it (install age under 24 hours), so the
//!   `VSCodeAPI/env/isNewAppInstall` tile is `false`.
//! - `NewInstallMarker(<AppDataDir>) -> PathBuf` and
//!   `IsNewAppInstallAt(<AppDataDir>) -> bool`: the
//!   `User/globalStorage/storage.json` marker and the
//!   `environment.isNewAppInstall` policy (`true` until the marker exists).
//! - `MUST` reuse one session ID and one cached machine ID across both
//!   payloads.
//! - `MUST` read every default-profile path from `Common::Profile::Layout`
//!   (mechanism: `Layout::Resources` and the layout path constants).
//! - Refuses unresolvable host directories, paths or URLs by returning
//!   `Error_Common::Enum::ConfigurationLoad` (mechanism: `Result` and `?`).
//! - Refuses a workspace-identifier error from `ApplicationState` by
//!   propagating it (mechanism: `Result` and `?`).
//!
//! ## Limits
//!
//! - Does not guarantee the generated machine ID was persisted; write and
//!   directory failures are logged and the ID is still returned.
//! - Does not guarantee `logsPath` exists; directory creation is best-effort.
//! - Does not filter disabled extensions itself; it asks
//!   `ExtensionManagement::Enablement::Disabled`.
//! - Does not recover separate extension-default layers: the merged
//!   `GlobalConfiguration` map (defaults + user + workspace and, in a
//!   single-folder workspace, the workspace settings file, normalized) is sent
//!   as `defaults.contents`, with the user/workspace/folder settings files
//!   added as their own layers.
//!
//! Cohesive mechanism: `ConstructSandboxConfiguration` and
//! `ConstructExtensionHostInitializationData` share the session/machine caches
//! and the `GetOrGenerateMachineID` helper.

use std::{
	collections::HashMap,
	env,
	path::{Path, PathBuf},
	sync::{Arc, OnceLock},
};

/// Stable session ID for the lifetime of this process. Generated once on
/// first access and reused by every call to `ConstructSandboxConfiguration`
/// and `ConstructExtensionHostInitializationData` so extensions comparing
/// `telemetryInfo.sessionID` across calls see the same value.
static SessionCache:OnceLock<String> = OnceLock::new();

/// Returns the process-wide session ID, generating it on first access.
pub(crate) fn SessionID() -> &'static str {
	SessionCache.get_or_init(|| Uuid::new_v4().to_string())
}

/// Process-lifetime cache for the persistent machine ID. Both
/// `ConstructSandboxConfiguration` and
/// `ConstructExtensionHostInitializationData` need the ID; without the
/// cache the machine-id file is read from disk twice per boot.
static MachineCache:OnceLock<String> = OnceLock::new();

use Common::{
	Environment::{Requires::Trait as _, Values::Trait as _},
	Error::Common as Error_Common,
	ExtensionManagement,
	ExtensionManagement::Trait as _,
	Workspace,
	Workspace::Provider::Trait as _,
};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager, Wry};
use uuid::Uuid;

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	Environment::MountainEnvironment::MountainEnvironment,
	dev_log,
};

/// The seeded `telemetryInfo.firstSessionDate` for the extension host.
///
/// Vanilla `extHost.api.impl.ts` computes the extension API
/// `env.isNewAppInstall` from this value (install age under 24 hours; an
/// unparsable date is `false`), so the fixed 2024-01-01 seed makes that API
/// value `false`. It is distinct from `environment.isNewAppInstall`, which
/// tracks the storage marker below.
pub const FirstSessionDate:&str = "2024-01-01T00:00:00.000Z";

/// The app-data-relative marker whose existence ends the
/// `environment.isNewAppInstall` new-install state:
/// `User/globalStorage/storage.json`.
pub fn NewInstallMarker(AppDataDir:&Path) -> PathBuf {
	AppDataDir
		.join(Common::Profile::Layout::GlobalStorageDir)
		.join("storage.json")
}

/// Whether the profile at `AppDataDir` is still a new app install: `true`
/// while `User/globalStorage/storage.json` does not exist and `false` once it
/// does.
///
/// This owns `IExtensionHostInitData.environment.isNewAppInstall` only. The
/// extension API `env.isNewAppInstall` surface is a different field: vanilla
/// computes it from `telemetryInfo.firstSessionDate` (the [`FirstSessionDate`]
/// seed), so the `VSCodeAPI/env/isNewAppInstall` tile is `false` regardless of
/// this marker.
pub fn IsNewAppInstallAt(AppDataDir:&Path) -> bool {
	!NewInstallMarker(AppDataDir).exists()
}

/// Loads the persistent machine ID from `machine-id.txt` in `app_data_dir`,
/// generating and saving a new UUID when the file is missing or empty.
///
/// Read, directory-creation and write failures are logged; the generated ID is
/// returned and cached even when it could not be persisted.
async fn GetOrGenerateMachineID(app_data_dir:&PathBuf) -> String {
	// Process-lifetime cache: the second caller per boot skips the disk
	// read entirely.
	match MachineCache.get() {
		Some(Cached) => {
			return Cached.clone();
		},

		None => {},
	}

	let machine_id_path = app_data_dir.join("machine-id.txt");

	// Try to load existing machine ID using async I/O so the Tokio
	// worker thread is not parked during the disk read at boot.
	match tokio::fs::read_to_string(&machine_id_path).await {
		Ok(content) => {
			let trimmed = content.trim();

			if !trimmed.is_empty() {
				dev_log!(
					"cocoon",
					"[InitializationData] Loaded existing machine ID from disk"
				);

				return MachineCache
					.get_or_init(|| trimmed.to_string())
					.clone();
			}
		},

		Err(_) => {},
	}

	// Generate and save new machine ID
	let new_machine_id = Uuid::new_v4().to_string();

	// Ensure directory exists
	match machine_id_path.parent() {
		Some(parent) => {
			match tokio::fs::create_dir_all(parent).await {
				Err(e) => {
					dev_log!(
						"cocoon",
						"warn: [InitializationData] Failed to create machine \
						 ID directory: {}",
						e
					);
				},

				Ok(_) => {},
			}
		},

		None => {},
	}

	// Save to disk
	match tokio::fs::write(&machine_id_path, &new_machine_id).await {
		Err(e) => {
			dev_log!(
				"cocoon",
				"warn: [InitializationData] Failed to persist machine ID to \
				 disk: {}",
				e
			);
		},

		Ok(_) => {
			dev_log!(
				"cocoon",
				"[InitializationData] Generated and persisted new machine ID"
			);
		},
	}

	MachineCache.get_or_init(|| new_machine_id).clone()
}

/// Constructs the `ISandboxConfiguration` payload needed by the `Sky` frontend.
///
/// # Errors
///
/// Returns `Error_Common::Enum::ConfigurationLoad` when a host directory cannot
/// be resolved or the workspace identifier fails.
pub async fn ConstructSandboxConfiguration(
	ApplicationHandle:&AppHandle<Wry>,

	ApplicationState:&Arc<ApplicationState>,
) -> Result<Value, Error_Common::Enum> {
	dev_log!(
		"cocoon",
		"[InitializationData] Constructing ISandboxConfiguration for Sky."
	);

	let PathResolver = ApplicationHandle.path();

	let AppRootURI = PathResolver.resource_dir().map_err(|Error| {
		Error_Common::Enum::ConfigurationLoad {
			Description:format!(
				"Failed to resolve resource directory (app root): {}",
				Error
			),
		}
	})?;

	let AppDataDir = PathResolver.app_data_dir().map_err(|Error| {
		Error_Common::Enum::ConfigurationLoad {
			Description:format!(
				"Failed to resolve app data directory: {}",
				Error
			),
		}
	})?;

	let HomeDir = PathResolver.home_dir().map_err(|Error| {
		Error_Common::Enum::ConfigurationLoad {
			Description:format!("Failed to resolve home directory: {}", Error),
		}
	})?;

	let TmpDir = env::temp_dir();

	let BackupPath = AppDataDir
		.join("Backups")
		.join(ApplicationState.GetWorkSpaceIdentifier()?);

	// `logsPath` is a required field of `ISandboxConfiguration`. VS Code reads
	// it via `NativeWorkbenchEnvironmentService.logsHome` →
	// `URI.file(logsPath)`. Missing it leaves logsPath=undefined →
	// URI.file(undefined).fsPath=undefined → path.join(undefined,"...") →
	// "The path argument must be of type string".
	let LogsPath = AppDataDir
		.join("logs")
		.join(crate::IPC::DevLog::SessionTimestamp::Fn());

	let _ = std::fs::create_dir_all(&LogsPath);

	let Platform = match env::consts::OS {
		"windows" => "win32",

		"macos" => "darwin",

		"linux" => "linux",

		_ => "unknown",
	};

	let Arch = match env::consts::ARCH {
		"x86_64" => "x64",

		"aarch64" => "arm64",

		"x86" => "ia32",

		_ => "unknown",
	};

	let Node = crate::ProcessManagement::NodeResolver::ResolveNodeBinary::Fn(
		ApplicationHandle,
	);

	let Versions = json!({
		// The actual system webview version
		"chrome": tauri::webview_version().unwrap_or_else(|_| "unknown".to_string()),

		// Explicitly signal we are not in Electron
		"electron": "0.0.0-tauri",

		"mountain": ApplicationHandle.package_info().version.to_string(),

		// The resolved Node binary the extension host runs on
		"node": crate::ProcessManagement::NodeResolver::QueryNodeVersion::Fn(
			&Node.Path,
		)
		.map(|Each| Each.trim_start_matches('v').to_string())
		.unwrap_or_else(|| "unknown".to_string())
	});

	// Load or generate persistent machine ID
	let machine_id = GetOrGenerateMachineID(&AppDataDir).await;

	// Build the `profiles` section outside the main `json!` call to avoid
	// exceeding the macro's recursion limit (default 64). Each nested json!
	// call here is shallow enough to compile without issue.
	let UserProfile = AppDataDir.join(Common::Profile::Layout::UserDir);

	// Helper closure: build a URI payload object for a filesystem
	// path. `file::Fn` puts the path in URI form (Windows drive paths
	// become `/C:/...`, UNC hosts go to `authority`), which `URI.revive` on
	// the extension-host side expects.
	let FileURI = |P:std::path::PathBuf| -> serde_json::Value {
		crate::VSCode::base::common::uri::URI::file::Fn(P.to_string_lossy())
	};

	// Every default-profile resource path comes from `Common::Profile::Layout`.
	let mut DefaultProfileMap = serde_json::Map::new();

	for (Key, Path) in Common::Profile::Layout::Resources {
		DefaultProfileMap
			.insert((*Key).to_string(), FileURI(AppDataDir.join(Path)));
	}

	DefaultProfileMap.insert(
		"id".to_string(),
		json!(Common::Profile::Layout::DefaultProfileID),
	);

	DefaultProfileMap.insert("isDefault".to_string(), json!(true));

	DefaultProfileMap
		.insert("location".to_string(), FileURI(UserProfile.clone()));

	DefaultProfileMap.insert(
		"name".to_string(),
		json!(Common::Profile::Layout::DefaultProfileName),
	);

	let DefaultProfile = Value::Object(DefaultProfileMap);

	let ProfilesSection = json!({
		"all": [DefaultProfile.clone()],
		"home": FileURI(AppDataDir.join(Common::Profile::Layout::ProfilesDir)),
		"profile": DefaultProfile
	});

	// Pre-build other nested sections that contribute heavily to the token
	// count of the outer json! call and could push it past the limit.
	let NLSSection = json!({
		"availableLanguages": SandboxAvailableLanguages(ApplicationState.as_ref()),
		"language": SandboxLanguage(ApplicationState.as_ref()),
		"messages": []
	});

	// Product identity comes from the frozen product descriptor
	// (`Generated/Rest/Freezes.rs`, sealed by the build's Lock), falling back
	// to the generated environment table when no freeze row exists. A frozen
	// value wins over the process environment, so the identity cannot drift
	// at launch.
	fn Unquote(Raw:&str) -> String {
		M!(Take_Ok_Or(
			serde_json::from_str::<String>(Raw),
			Each,
			_,
			Raw.to_string()
		))
	}

	let Frozen = |Field:&str| -> Option<String> {
		let Variant = M!(env::var("ProductFlavor") |> Default);

		let mut Fallback:Option<&'static str> = None;

		for (_, Row_Variant, Kind, _, Row_Key, Raw, ..) in
			crate::Surface::Freezes::ALL
		{
			if *Kind != "Product" || *Row_Key != Field {
				continue;
			}

			if !Variant.is_empty() && *Row_Variant == Variant {
				return Some(Unquote(Raw));
			}

			if Fallback.is_none() {
				Fallback = Some(*Raw);
			}
		}

		Fallback.map(Unquote)
	};

	let Product = |Field:&str, Env_Key:&str| {
		M!(Take_Some_Or(
			Frozen(Field),
			Each,
			M!(crate::LandFixTier::Resolve(Env_Key) |> Default)
		))
	};

	let OSSection = json!({
		"arch": env::consts::ARCH,
		"hostname": "land",
		"release": "22.0.0",
	});

	// The workbench's `IProductService` is the full product document, not a
	// hand-picked subset: VS Code reads many upstream product fields
	// unguarded (`builtInExtensionsEnabledWithAutoUpdates`, `quality`,
	// `extensionsGallery`, ...). Read the same `product.json` the page loads
	// from the application root (`Sky/Target/product.json` in dev,
	// `Resources/product.json` in the bundle) and overlay the frozen
	// identity fields so the identity cannot drift; the subset stays as the
	// fallback when the file is missing or unreadable.
	let IdentitySection = json!({
		"applicationName": Product("applicationName", "ProductApplicationName"),
		"dataFolderName": Product("dataFolderName", "ProductDataFolderName"),
		"embedderIdentifier": Product("embedderIdentifier", "ProductEmbedderIdentifier"),
		"nameLong": Product("nameLong", "ProductNameLong"),
		"nameShort": Product("nameShort", "ProductNameShort"),
		"sharedDataFolderName": Product("sharedDataFolderName", "ProductDataFolderName"),
		"version": Product("version", "ProductVersion"),
	});

	let ProductSection = match crate::IPC::WindServiceHandlers::Utilities::ApplicationRoot::Get::Fn()

	{
		Some(Root) => {
			let ProductPath = std::path::Path::new(&Root).join("product.json");

			match std::fs::read_to_string(&ProductPath)
				.ok()
				.and_then(|Text| serde_json::from_str::<Value>(&Text).ok())

			{
				Some(Value::Object(mut Base)) => {
					if let Some(Overlay) = IdentitySection.as_object() {
						for (Key, Entry) in Overlay {
							Base.insert(Key.clone(), Entry.clone());
						}
					}

					Value::Object(Base)
				},

				_ => IdentitySection.clone(),
			}
		},

		None => IdentitySection.clone(),
	};

	Ok(json!({
		// During rapid startup/restart the "main" webview window may not
		// exist yet; fall back to its known label instead of panicking.
		"windowId": ApplicationHandle
			.get_webview_window("main")
			.map(|Window| Window.label().to_string())
			.unwrap_or_else(|| "main".to_string()),

		// Persistent machine ID loaded from or written to `machine-id.txt` in
		// the app data directory.
		"machineId": machine_id,

		"sessionId": SessionID(),

		"logLevel": log::max_level() as i32,

		"userEnv": env::vars().collect::<HashMap<_,_>>(),

		// `INativeWindowConfiguration.appRoot` - plain OS filesystem path.
		// VS Code's `AbstractNativeEnvironmentService.appRoot` returns this
		// string directly and passes it to `path.join(appRoot, ...)`.
		// Previously sent as a `file://` URL which caused `URI.file(fileUrl)`
		// to construct a URI with path `/file:///...` (double-scheme), making
		// every downstream `path.join` operate on a malformed base.
		"appRoot": AppRootURI.to_string_lossy(),

		"appName": ApplicationHandle.package_info().name.clone(),

		"appUriScheme": crate::Environment::MountainEnvironment::EnvironmentProvider::ResolveUriScheme(),

		"appLanguage": SandboxLanguage(ApplicationState.as_ref()),

		"appHost": "desktop",

		"platform": Platform,

		"arch": Arch,

		"versions": Versions,

		"execPath": M!(env::current_exe() |> Default).to_string_lossy(),

		// Plain OS paths for all home/data/tmp/backup.
		// VS Code wraps these in `URI.file(path)` and `path.join(path, ...)`;
		// both require a real filesystem path, not a `file://` URL string.
		"homeDir": HomeDir.to_string_lossy(),

		"tmpDir": TmpDir.to_string_lossy(),

		"userDataDir": AppDataDir.to_string_lossy(),

		"backupPath": BackupPath.to_string_lossy(),

		"logsPath": LogsPath.to_string_lossy(),

		// `ISandboxConfiguration.codeCachePath` - read without a null-guard
		// by the bundled workbench's V8 code-cache loader.
		"codeCachePath": AppDataDir.join("code-cache").to_string_lossy(),

		// Required non-optional fields in INativeWindowConfiguration.
		// Missing these causes crashes in NativeWorkbenchEnvironmentService getters
		// that access them without null-checks.
		"perfMarks": [],

		"colorScheme": { "dark": false, "highContrast": false },

		"loggers": [],

		"mainPid": std::process::id(),

		"os": OSSection,

		"nls": NLSSection,

		// Pre-built above to keep this json! call under the macro recursion
		// limit.
		"productConfiguration": ProductSection,

		"resourcesPath": M!(PathResolver.resource_dir() |> Default).to_string_lossy(),

		"VSCODE_CWD": M!(env::current_dir() |> Default).to_string_lossy(),

		// Pre-built outside json! to avoid macro recursion limit (see above).
		"profiles": ProfilesSection,

		// Required non-optional fields added defensively to avoid future
		// workbench crashes on properties accessed without null-checks.
		"sqmId": "",
		"devDeviceId": "",
		"isPortable": false,
		"autoDetectHighContrast": true,
		"accessibilitySupport": false,
		"isInitialStartup": false,
	}))
}

/// Inserts one settings entry into `Tree`, splitting dotted keys into nested
/// object nodes (mirrors vanilla `toValuesTree`).
fn InsertSetting(
	Tree:&mut serde_json::Map<String, Value>,

	Key:&str,

	Entry:Value,
) {
	let Parts:Vec<&str> = Key.split('.').collect();

	let (Last, Parents) = match Parts.split_last() {
		Some((Last, Parents)) => (*Last, Parents),

		None => return,
	};

	let mut Current = Tree;

	for Segment in Parents {
		let Child = Current
			.entry((*Segment).to_string())
			.or_insert_with(|| Value::Object(serde_json::Map::new()));

		if !Child.is_object() {
			*Child = Value::Object(serde_json::Map::new());
		}

		match Child.as_object_mut() {
			Some(Next) => Current = Next,

			None => return,
		}
	}

	Current.insert(Last.to_string(), Entry);
}

/// Flattens one setting entry into dotted leaf keys, appending to `Out`.
fn FlattenSettingKeys(Prefix:&str, Entry:&Value, Out:&mut Vec<String>) {
	match Entry.as_object() {
		Some(Object) if !Object.is_empty() => {
			for (Key, Child) in Object {
				FlattenSettingKeys(&format!("{}.{}", Prefix, Key), Child, Out);
			}
		},

		_ => {
			if !Prefix.is_empty() && !Out.iter().any(|Each| Each == Prefix) {
				Out.push(Prefix.to_string());
			}
		},
	}
}

/// Returns the language identifiers of a `[<lang>]` override key when the key
/// matches vanilla `OVERRIDE_PROPERTY_REGEX`; otherwise `None`.
fn OverrideIdentifiers(Key:&str) -> Option<Vec<String>> {
	let mut Rest = Key;

	let mut Identifiers:Vec<String> = Vec::new();

	while !Rest.is_empty() {
		let Inner = match Rest.strip_prefix('[') {
			Some(Inner) => Inner,

			None => return None,
		};

		let End = match Inner.find(']') {
			Some(End) => End,

			None => return None,
		};

		let Identifier = Inner[..End].trim();

		if !Identifier.is_empty()
			&& !Identifiers.iter().any(|Each| Each == Identifier)
		{
			Identifiers.push(Identifier.to_string());
		}

		Rest = &Inner[End + 1..];
	}

	if Identifiers.is_empty() { None } else { Some(Identifiers) }
}

/// Builds one vanilla `ConfigurationModel` (`{ contents, keys, overrides }`)
/// from a settings map. The raw map is normalized first (dotted top-level keys
/// and dotted keys inside `[<language>]` blocks split into nested objects), so
/// mixed flat and nested input yields one `contents` tree (`editor.fontSize`
/// becomes `editor: { fontSize }`), `keys` lists the flattened dotted leaf
/// paths, and `[<language>]` blocks also produce an `overrides` entry with
/// `identifiers`, `keys` and `contents`.
fn ConfigurationModelOf(Raw:&Value) -> Value {
	let mut Contents = serde_json::Map::new();

	let mut Keys:Vec<String> = Vec::new();

	let mut Overrides:Vec<Value> = Vec::new();

	let Normalized = match Raw.as_object() {
		Some(Object) => {
			crate::Environment::ConfigurationProvider::Loading::NormalizeSettingsTree(
				Object,
			)
		},

		None => serde_json::Map::new(),
	};

	{
		for (Key, Entry) in &Normalized {
			match OverrideIdentifiers(Key) {
				Some(Identifiers) => {
					if let Some(Inner) = Entry.as_object() {
						let mut Block = serde_json::Map::new();

						for (InnerKey, InnerValue) in Inner {
							InsertSetting(
								&mut Block,
								InnerKey,
								InnerValue.clone(),
							);
						}

						let mut OverrideKeys:Vec<String> = Vec::new();

						for (InnerKey, InnerValue) in &Block {
							FlattenSettingKeys(
								InnerKey,
								InnerValue,
								&mut OverrideKeys,
							);
						}

						Contents
							.insert(Key.clone(), Value::Object(Block.clone()));

						Keys.push(Key.clone());

						Overrides.push(json!({
							"contents": Value::Object(Block),
							"identifiers": Identifiers,
							"keys": OverrideKeys,
						}));
					} else {
						Contents.insert(Key.clone(), Entry.clone());

						Keys.push(Key.clone());
					}
				},

				None => {
					InsertSetting(&mut Contents, Key, Entry.clone());

					FlattenSettingKeys(Key, Entry, &mut Keys);
				},
			}
		}
	}

	json!({
		"contents": Value::Object(Contents),
		"keys": Keys,
		"overrides": Overrides,
	})
}

/// Reads one settings file into a JSON object; missing, unreadable or
/// non-object files yield `{}`.
fn ReadSettingsFile(Path:Option<&std::path::Path>) -> Value {
	Path.and_then(|File| std::fs::read_to_string(File).ok())
		.and_then(|Text| serde_json::from_str::<Value>(&Text).ok())
		.filter(Value::is_object)
		.unwrap_or_else(|| Value::Object(serde_json::Map::new()))
}

/// Builds the vanilla `IConfigurationInitData` payload from raw settings maps.
fn BuildConfigurationInitData(
	Merged:&Value,

	User:&Value,

	Workspace:&Value,

	Folders:&[(Value, Value)],
) -> Value {
	let Empty = || json!({ "contents": {}, "keys": [], "overrides": [] });

	let FoldersWire:Vec<Value> = Folders
		.iter()
		.map(|(URI, Settings)| json!([URI, ConfigurationModelOf(Settings)]))
		.collect();

	json!({
		"application": Empty(),
		"configurationScopes": [],
		"defaults": ConfigurationModelOf(Merged),
		"folders": FoldersWire,
		"policy": Empty(),
		"userLocal": ConfigurationModelOf(User),
		"userRemote": Empty(),
		"workspace": ConfigurationModelOf(Workspace),
	})
}

/// Builds the vanilla `IConfigurationInitData` payload for the hosted
/// extension host from Mountain's merged configuration and settings files.
///
/// The merged `GlobalConfiguration` map (defaults + user + workspace and, in a
/// single-folder workspace, the workspace settings file, normalized) is sent
/// as `defaults.contents`; the user settings file, workspace settings file and
/// each open folder's `.vscode/settings.json` are sent as their own
/// `userLocal`, `workspace` and `folders` layers so `inspect` and
/// resource-scoped reads see the real scope of a value.
pub(crate) fn ConstructConfigurationInitializationData(
	Environment:&MountainEnvironment,
) -> Value {
	let Merged =
		Environment.ApplicationState.Configuration.GetGlobalConfiguration();

	let UserPath = Environment
		.ApplicationHandle
		.path()
		.app_config_dir()
		.map(|Directory| Directory.join("settings.json"))
		.ok();

	let WorkspacePath =
		Environment.ApplicationState.Workspace.GetConfigurationPath();

	let User = ReadSettingsFile(UserPath.as_deref());

	let Workspace = ReadSettingsFile(WorkspacePath.as_deref());

	let Folders:Vec<(Value, Value)> = Environment
		.ApplicationState
		.Workspace
		.GetWorkSpaceFolders()
		.into_iter()
		.filter_map(|Folder| {
			let Root = Folder.URI.to_file_path().ok()?;

			let SettingsPath = Root.join(".vscode").join("settings.json");

			let Settings = ReadSettingsFile(Some(SettingsPath.as_path()));

			// `file::Fn` yields decoded URI components (Windows drive and
			// UNC forms included), the same shape `URI.revive` expects.
			Some((
				crate::VSCode::base::common::uri::URI::file::Fn(
					Root.to_string_lossy().into_owned(),
				),
				Settings,
			))
		})
		.collect();

	BuildConfigurationInitData(&Merged, &User, &Workspace, &Folders)
}

/// Sends the full `IConfigurationInitData` plus vanilla
/// `IConfigurationChange` to Cocoon as the `configuration.changed` Vine
/// notification. Send failures are logged and swallowed.
pub(crate) async fn SendCocoonConfigurationChanged(
	Environment:&MountainEnvironment,

	Keys:Vec<String>,

	Overrides:Value,
) {
	let Configuration = ConstructConfigurationInitializationData(Environment);

	let Payload = json!({
		"change": { "keys": Keys, "overrides": Overrides },
		"configuration": Configuration,
	});

	match crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),
		"configuration.changed".to_string(),
		Payload,
	)
	.await
	{
		Ok(()) => {},

		Err(Error) => {
			dev_log!(
				"config",
				"warn: [InitializationData] configuration.changed Cocoon \
				 notify failed: {:?}",
				Error
			);
		},
	}
}

/// Constructs the `IExtensionHostInitData` payload sent to `Cocoon`.
///
/// # Errors
///
/// Returns `Error_Common::Enum::ConfigurationLoad` when AppRoot, app data, log
/// directory or a directory URL cannot be resolved, and propagates extension
/// or workspace provider errors.
pub async fn ConstructExtensionHostInitializationData(
	Environment:&MountainEnvironment,
) -> Result<Value, Error_Common::Enum> {
	dev_log!(
		"cocoon",
		"[InitializationData] Constructing IExtensionHostInitData for Cocoon."
	);

	let ApplicationState = &Environment.ApplicationState;

	let ApplicationHandle = &Environment.ApplicationHandle;

	let ExtensionManagementProvider:Arc<dyn ExtensionManagement::Trait> =
		Environment.Require();

	let ExtensionsDTO = ExtensionManagementProvider.GetExtensions().await?;

	// Disabled extensions stay in the scanned list (the workbench must list
	// them so the user can enable them again) but are left out of the host's
	// registry, so startup activation events cannot reach them.
	let Disabled =
		crate::ExtensionManagement::Enablement::Disabled(Environment);

	let ExtensionsDTO:Vec<Value> = ExtensionsDTO
		.into_iter()
		.filter(|Each| {
			let ID = Each
				.get("identifier")
				.and_then(|Each| Each.get("value"))
				.and_then(|Each| Each.as_str())
				.unwrap_or("")
				.to_lowercase();

			!Disabled.iter().any(|Each| Each == &ID)
		})
		.collect();

	// VS Code's `IExtensionHostInitData.extensions` is a record, not an array:
	// `{ allExtensions, myExtensions, activationEvents, versionId }`. Build the
	// per-identifier activation-event map and the `myExtensions` identifier
	// list from the scanned DTOs so the vanilla extension host can construct
	// its registries without crashing on `allExtensions.forEach`.
	let ActivationEvents:Value = {
		let mut Map = serde_json::Map::new();

		for Each in &ExtensionsDTO {
			let Identifier = Each
				.get("identifier")
				.and_then(|Value| Value.get("value"))
				.and_then(Value::as_str)
				.unwrap_or("");

			if Identifier.is_empty() {
				continue;
			}

			let Events = Each
				.get("activationEvents")
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default();

			Map.insert(Identifier.to_lowercase(), Value::Array(Events));
		}

		Value::Object(Map)
	};

	let MyExtensions:Vec<Value> = ExtensionsDTO
		.iter()
		.filter_map(|Each| Each.get("identifier").cloned())
		.map(|Identifier| {
			if let Some(Text) = Identifier.as_str() {
				json!({ "_lower": Text.to_lowercase(), "value": Text })
			} else if let Some(Object) = Identifier.as_object() {
				let Text =
					Object.get("value").and_then(Value::as_str).unwrap_or("");

				json!({ "_lower": Text.to_lowercase(), "value": Text })
			} else {
				Identifier
			}
		})
		.collect();

	crate::ExtensionManagement::Enablement::Remember(Environment);

	let WorkspaceProvider:Arc<dyn Workspace::Provider::Trait> =
		Environment.Require();

	let WorkSpaceName = WorkspaceProvider
		.GetWorkSpaceName()
		.await?
		.unwrap_or_else(|| "Mountain Workspace".to_string());

	// Scope the MutexGuard so it is dropped before any `.await` below.
	// `MutexGuard<T>` is not `Send`; holding it across an await makes the
	// future non-Send, breaking `tauri::async_runtime::spawn`. Extract the
	// two scalars needed for logging before moving `FoldersWire` into
	// `WorkSpaceDTO` - no clone required.
	let WorkSpaceDTO = {
		let Guard = ApplicationState.Workspace.GetWorkSpaceFolders();

		// Cocoon's `WorkSpaceNamespace/Index.ts` reads
		// `ExtensionHostInitData.workspace.folders` at shim construction time,
		// then mutates the same array in place on `$deltaWorkSpaceFolders`. If
		// `folders` is missing from the init payload, every
		// `vscode.workspace.workspaceFolders` read returns `[]` until a delta
		// fires - which means the git extension boots with zero folders to
		// scan and never calls `createSourceControl`. Emit the folder list
		// inline so extensions that read `workspaceFolders` synchronously in
		// their `activate()` (vscode.git, eamodio.gitlens, typescript) see
		// the real folders.
		let FoldersWire:Vec<Value> = Guard
			.iter()
			.map(|Folder| {
				json!({
					"index": Folder.Index,
					"name": Folder.GetDisplayName(),
					"uri": Folder.URI.to_string(),
				})
			})
			.collect();

		// Extract logging scalars before FoldersWire is moved - avoids clone.
		let FolderCount = FoldersWire.len();

		let IsEmpty = Guard.is_empty();

		drop(Guard); // guard released; no await points follow inside this block

		dev_log!(
			"cocoon",
			"[InitializationData] FoldersWire count={} sample0={}",
			FolderCount,
			FoldersWire
				.first()
				.map(|F| F.to_string())
				.unwrap_or_else(|| "<none>".into())
		);

		if IsEmpty {
			Value::Null
		} else {
			json!({
				"configuration": ApplicationState.Workspace.GetConfigurationPath().as_ref().map(|p| p.to_string_lossy()),
				"folders": FoldersWire, // moved in - zero extra allocation
				"id": ApplicationState.GetWorkSpaceIdentifier()?,
				"isUntitled": ApplicationState.Workspace.GetConfigurationPath().is_none(),
				"name": WorkSpaceName,
				"transient": false
			})
		}
	};

	let PathResolver = ApplicationHandle.path();

	let AppRoot = PathResolver
		.resource_dir()
		.ok()
		.filter(|P| !P.as_os_str().is_empty() && P.exists())
		.or_else(|| {
			// Tauri's `resource_dir()` returns Err (or an empty/missing
			// path) for raw-binary launches outside the bundle. Probe two
			// fallback layouts so both `.app` and dev launches resolve:
			//
			//   1. `.app/Contents/MacOS/<bin>` → `Contents/Resources/` (shipped
			//      bundle, raw-binary launch from inside the bundle tree).
			//   2. `Element/Mountain/Target/<profile>/<bin>` →
			//      `Element/Sky/Target/` (monorepo dev / raw release).
			let ExeDir = M!(std::env::current_exe()
				.ok()
				.and_then(|P| P.parent().map(|D| D.to_path_buf()))
				|> Default);

			let BundleResources = ExeDir.join("../Resources");

			if BundleResources.exists() {
				return Some(
					BundleResources.canonicalize().unwrap_or(BundleResources),
				);
			}

			let SkyTarget = ExeDir.join("../../../Sky/Target");

			if SkyTarget.exists() {
				return Some(SkyTarget.canonicalize().unwrap_or(SkyTarget));
			}

			None
		})
		.ok_or_else(|| {
			Error_Common::Enum::ConfigurationLoad {
				Description:"Could not resolve AppRoot from resource_dir, \
				             ../Resources, or ../../../Sky/Target"
					.to_string(),
			}
		})?;

	let AppData = PathResolver.app_data_dir().map_err(|Error| {
		Error_Common::Enum::ConfigurationLoad { Description:Error.to_string() }
	})?;

	let LogsLocation = PathResolver.app_log_dir().map_err(|Error| {
		Error_Common::Enum::ConfigurationLoad { Description:Error.to_string() }
	})?;

	let WorkSpaceStorage =
		AppData.join(Common::Profile::Layout::WorkspaceStorageDir);

	// `Url::from_directory_path` fails on relative paths (common in dev
	// launches); propagate as ConfigurationLoad instead of panicking.
	let DirectoryURL =
		|Path:&std::path::Path| -> Result<url::Url, Error_Common::Enum> {
			url::Url::from_directory_path(Path).map_err(|()| {
				Error_Common::Enum::ConfigurationLoad {
					Description:format!(
						"Failed to build directory URL for {}",
						Path.display()
					),
				}
			})
		};

	// Vanilla `IConfigurationInitData` for the hosted extension host:
	// Mountain's merged settings plus the per-scope settings files. Attached
	// as `landConfiguration` so Cocoon's `Protocol/InitData.ts` preserves it
	// and `Protocol/Drive.ts` initializes the ext-host configuration provider
	// with real contents instead of empty scopes.
	let LandConfiguration =
		ConstructConfigurationInitializationData(Environment);

	// Ext-host `IEnvironment` shell and new-install flags. The shell comes from
	// the same terminal-profile resolution as `env.shell`; an unresolved shell
	// falls back to the platform environment. The new-install flag is the
	// `environment.isNewAppInstall` field: true until
	// `User/globalStorage/storage.json` exists (`IsNewAppInstallAt`), distinct
	// from the extension API `env.isNewAppInstall` tile derived from
	// `telemetryInfo.firstSessionDate`.
	let Shell = Environment
		.GetShell()
		.await
		.ok()
		.flatten()
		.or_else(|| env::var("SHELL").ok().filter(|Text| !Text.is_empty()))
		.or_else(|| env::var("COMSPEC").ok().filter(|Text| !Text.is_empty()))
		.unwrap_or_default();

	let IsNewAppInstall = IsNewAppInstallAt(&AppData);

	Ok(json!({

		// Cocoon's `Drive` calls `$startExtensionHost` itself; a true value
		// would auto-start and make that explicit call throw
		// "Extension host is already started!".
		"autoStart": false,

		// Product version, commit and quality resolve through
		// `LandFixTier::Resolve`, which prefers the runtime environment over
		// the baked `.env.Land` table. `Tauri's package_info().version` reads
		// tauri.conf.json, which still carries a placeholder "0.0.1" - not
		// trusted for extension compat checks. `ProductVersion` is the
		// canonical value shared with Wind and Cocoon.
		"commit": crate::LandFixTier::Resolve("ProductCommit")
			.unwrap_or_else(|| String::from("dev")),

		"consoleForward": { "includeStack": true, "logNative": true },

		"environment": {

			"appHost": "desktop",

			"appLanguage": ExtensionHostLanguage(Environment).await,

			"appName": crate::TauriConfig::ProductName,

			"appRoot": DirectoryURL(&AppRoot)?,

			"appUriScheme": crate::Environment::MountainEnvironment::EnvironmentProvider::ResolveUriScheme(),

			"extensionDevelopmentLocationURI": [],

			"extensionLogLevel": [["info", "Default"]],

			"extensionTestsLocationURI": Value::Null,

			"globalStorageHome": DirectoryURL(&AppData.join(Common::Profile::Layout::GlobalStorageDir))?,

			"isExtensionDevelopmentDebug": false,

			"isExtensionTelemetryLoggingOnly": true,

			"isNewAppInstall": IsNewAppInstall,

			"isPortable": false,

			"shell": Shell,

			"workspaceStorageHome": DirectoryURL(&WorkSpaceStorage)?,

		},

		"extensions": {
			"activationEvents": ActivationEvents,
			"allExtensions": ExtensionsDTO,
			"myExtensions": MyExtensions,
			"versionId": 1,
		},

		"landConfiguration": LandConfiguration,

		"logLevel": log::max_level() as i32,

		"logsLocation": DirectoryURL(&LogsLocation)?,

		"parentPid": std::process::id(),

		"quality": crate::LandFixTier::Resolve("ProductQuality")
			.unwrap_or_else(|| String::from("development")),

		"remote": {

			"authority": Value::Null,

			"connectionData": Value::Null,

			"isRemote": false,

		},

		"telemetryInfo": {

			"firstSessionDate": FirstSessionDate,

			"machineId": GetOrGenerateMachineID(&AppData).await,

			"msftInternal": false,

			"sessionId": SessionID()
		},

		// UIKind.Desktop
		"uiKind": 1,

		"version": crate::LandFixTier::Resolve("ProductVersion").unwrap_or_else(|| {
			ApplicationHandle.package_info().version.to_string()
		}),

		"workspace": WorkSpaceDTO,
	}))
}

/// Resolves the sandbox configuration `appLanguage` from the merged global
/// configuration's `locale` setting (single-folder workspace settings and the
/// memory layer included; multi-root workspaceFolder layers are not applied
/// because this builder has no async environment), then the host environment,
/// defaulting to `en`.
fn SandboxLanguage(State:&ApplicationState) -> String {
	let Configured = State
		.Configuration
		.with_memory(|Memory| {
			Memory.get("locale").and_then(Value::as_str).map(str::to_string)
		})
		.or_else(|| {
			State.Configuration.with_global(|Global| {
				Global.get("locale").and_then(Value::as_str).map(str::to_string)
			})
		});

	crate::Environment::MountainEnvironment::EnvironmentProvider::ResolveLanguage(
		Configured.as_deref(),
	)
}

/// Builds the `nls.availableLanguages` label map: English plus the resolved
/// language when it is not English.
fn SandboxAvailableLanguages(State:&ApplicationState) -> Value {
	let Language = SandboxLanguage(State);

	let mut Languages = serde_json::Map::new();

	Languages.insert("en".to_string(), json!("English"));

	if Language != "en" {
		Languages.insert(
			Language.clone(),
			json!(crate::Environment::LocalizationProvider::LocaleLabel(
				&Language
			)),
		);
	}

	Value::Object(Languages)
}

/// Resolves the extension-host `appLanguage` through
/// `Environment::Values::Trait::GetLanguage` so Cocoon and the workbench see
/// the same normalized language.
async fn ExtensionHostLanguage(Environment:&MountainEnvironment) -> String {
	<MountainEnvironment as Common::Environment::Values::Trait>::GetLanguage(
		Environment,
	)
	.await
	.unwrap_or_else(|_| "en".to_string())
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::*;

	/// Dotted top-level keys become the nested `contents` tree
	/// `ConfigurationModel.getValue` walks, and `keys` lists the flattened
	/// leaf paths.
	#[test]
	fn ConfigurationModelNestsDottedKeysAndDerivesLeafKeys() {
		let Model = ConfigurationModelOf(&json!({
			"editor.fontSize": 14,
			"files.exclude": { "**/.git": true },
			"git.enabled": true,
		}));

		assert_eq!(
			Model["contents"],
			json!({
				"editor": { "fontSize": 14 },
				"files": { "exclude": { "**/.git": true } },
				"git": { "enabled": true },
			})
		);

		let mut Keys:Vec<String> = Model["keys"]
			.as_array()
			.unwrap()
			.iter()
			.map(|Each| Each.as_str().unwrap().to_string())
			.collect();

		Keys.sort();

		assert_eq!(
			Keys,
			vec![
				"editor.fontSize".to_string(),
				"files.exclude.**/.git".to_string(),
				"git.enabled".to_string(),
			]
		);

		assert_eq!(Model["overrides"], json!([]));
	}

	/// `[<language>]` blocks stay in `contents` (nested) and produce a vanilla
	/// override entry with `identifiers`, `keys` and `contents`.
	#[test]
	fn ConfigurationModelExtractsLanguageOverrides() {
		let Model = ConfigurationModelOf(&json!({
			"[javascript][typescript]": { "editor.tabSize": 4 },
			"[typescript]": { "editor.tabSize": 2 },
			"editor.tabSize": 8,
		}));

		assert_eq!(
			Model["contents"]["[typescript]"],
			json!({ "editor": { "tabSize": 2 } })
		);

		assert_eq!(Model["contents"]["editor"]["tabSize"], json!(8));

		let Overrides = Model["overrides"].as_array().unwrap();

		assert_eq!(Overrides.len(), 2);

		let Single = Overrides
			.iter()
			.find(|Each| Each["identifiers"] == json!(["typescript"]))
			.expect("typescript override");

		assert_eq!(Single["keys"], json!(["editor.tabSize"]));

		assert_eq!(Single["contents"], json!({ "editor": { "tabSize": 2 } }));

		let Combined = Overrides
			.iter()
			.find(|Each| {
				Each["identifiers"] == json!(["javascript", "typescript"])
			})
			.expect("combined override");

		assert_eq!(Combined["contents"], json!({ "editor": { "tabSize": 4 } }));
	}

	/// The override-key recognizer mirrors vanilla
	/// `OVERRIDE_PROPERTY_REGEX` + `overrideIdentifiersFromKey`.
	#[test]
	fn OverrideIdentifiersMatchesVanillaPattern() {
		assert_eq!(
			OverrideIdentifiers("[typescript]"),
			Some(vec!["typescript".to_string()])
		);

		assert_eq!(
			OverrideIdentifiers("[javascript][typescript]"),
			Some(vec!["javascript".to_string(), "typescript".to_string()])
		);

		assert_eq!(OverrideIdentifiers("editor.tabSize"), None);

		assert_eq!(OverrideIdentifiers("[typescript"), None);

		assert_eq!(OverrideIdentifiers("[]"), None);

		assert_eq!(OverrideIdentifiers(""), None);
	}

	/// The full payload has the six vanilla scopes, `folders` pairs and
	/// `configurationScopes`.
	#[test]
	fn BuildConfigurationInitDataEmitsVanillaScopesAndFolders() {
		let Folders = vec![(
			json!({
				"authority": "",
				"fragment": "",
				"path": "/work",
				"query": "",
				"scheme": "file",
			}),
			json!({ "editor.tabSize": 2 }),
		)];

		let Data = BuildConfigurationInitData(
			&json!({ "editor.fontSize": 14 }),
			&json!({ "editor.wordWrap": "on" }),
			&json!({ "git.enabled": false }),
			&Folders,
		);

		for Scope in [
			"defaults",
			"policy",
			"application",
			"userLocal",
			"userRemote",
			"workspace",
		] {
			assert!(Data[Scope]["contents"].is_object(), "{}", Scope);

			assert!(Data[Scope]["keys"].is_array(), "{}", Scope);

			assert!(Data[Scope]["overrides"].is_array(), "{}", Scope);
		}

		assert_eq!(
			Data["defaults"]["contents"]["editor"]["fontSize"],
			json!(14)
		);

		assert_eq!(
			Data["userLocal"]["contents"]["editor"]["wordWrap"],
			json!("on")
		);

		assert_eq!(
			Data["workspace"]["contents"]["git"]["enabled"],
			json!(false)
		);

		assert_eq!(Data["policy"]["contents"], json!({}));

		assert_eq!(Data["application"]["contents"], json!({}));

		assert_eq!(Data["userRemote"]["contents"], json!({}));

		assert_eq!(Data["configurationScopes"], json!([]));

		assert_eq!(Data["folders"][0][0]["scheme"], json!("file"));

		assert_eq!(
			Data["folders"][0][1]["contents"]["editor"]["tabSize"],
			json!(2)
		);
	}

	/// Empty/missing settings yield empty models rather than missing scopes.
	#[test]
	fn BuildConfigurationInitDataEmptySettingsYieldEmptyModels() {
		let Data = BuildConfigurationInitData(
			&Value::Null,
			&Value::Object(serde_json::Map::new()),
			&Value::Null,
			&[],
		);

		assert_eq!(
			Data["defaults"],
			json!({ "contents": {}, "keys": [], "overrides": [] })
		);

		assert_eq!(
			Data["userLocal"],
			json!({ "contents": {}, "keys": [], "overrides": [] })
		);

		assert_eq!(
			Data["workspace"],
			json!({ "contents": {}, "keys": [], "overrides": [] })
		);

		assert_eq!(Data["folders"], json!([]));

		assert_eq!(Data["configurationScopes"], json!([]));
	}

	/// The marker is the profile's `User/globalStorage/storage.json` path.
	#[test]
	fn NewInstallMarkerJoinsGlobalStorageStorageJson() {
		let Root = std::env::temp_dir().join(format!(
			"mountain-new-install-marker-{}",
			std::process::id()
		));

		assert_eq!(
			NewInstallMarker(&Root),
			Root.join(Common::Profile::Layout::GlobalStorageDir)
				.join("storage.json")
		);
	}

	/// `environment.isNewAppInstall` stays true until the storage marker
	/// exists, then turns false; the extension API tile is separate.
	#[test]
	fn IsNewAppInstallAtTracksStorageMarker() {
		let Root = std::env::temp_dir()
			.join(format!("mountain-new-install-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("temp root");

		assert!(IsNewAppInstallAt(&Root), "fresh profile is a new install");

		let Marker = NewInstallMarker(&Root);

		std::fs::create_dir_all(Marker.parent().expect("marker parent"))
			.expect("marker dir");

		std::fs::write(&Marker, "{}").expect("marker write");

		assert!(!IsNewAppInstallAt(&Root), "existing storage is not new");

		let _ = std::fs::remove_dir_all(&Root);
	}

	/// The telemetry seed is the fixed 2024-01-01 value that makes the
	/// extension API `env.isNewAppInstall` false.
	#[test]
	fn FirstSessionDateIsFixedSeed() {
		assert_eq!(FirstSessionDate, "2024-01-01T00:00:00.000Z");
	}
}
