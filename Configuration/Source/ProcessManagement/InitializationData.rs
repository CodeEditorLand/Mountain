//! # LibraryMountain::ProcessManagement::InitializationData: bootstrap payload builders
//!
//! ## Contract
//!
//! - `ConstructSandboxConfiguration(<ApplicationHandle>, <ApplicationState>) ->
//!   Result<Value, Error_Common::Enum>`: builds the `ISandboxConfiguration`
//!   payload for Sky (host paths, platform/arch mapping, versions,
//!   machine/session ids, user env, storage paths, profiles and product
//!   configuration).
//! - `ConstructExtensionHostInitializationData(<Environment>) -> Result<Value,
//!   Error_Common::Enum>`: builds the `IExtensionHostInitData` payload for
//!   Cocoon (environment URLs, enabled extensions, workspace folders, telemetry
//!   ids and version/quality/commit).
//! - `SessionID() -> &'static str`: returns the process-wide session UUID,
//!   generated once on first access.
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
//!
//! Cohesive mechanism: `ConstructSandboxConfiguration` and
//! `ConstructExtensionHostInitializationData` share the session/machine caches
//! and the `GetOrGenerateMachineID` helper.

use std::{
	collections::HashMap,
	env,
	path::PathBuf,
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
	Environment::Requires::Trait as _,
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

	// Helper closure: build a `URIComponents` JSON object for a filesystem
	// path. `FromFilePath::Fn` puts the path in URI form (Windows drive paths
	// become `/C:/...`, UNC hosts go to `authority`), which `URI.revive` on
	// the extension-host side expects.
	let FileURI = |P:std::path::PathBuf| -> serde_json::Value {
		crate::IPC::URIComponents::FromFilePath::Fn(P.to_string_lossy())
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
		"availableLanguages": { "en": "English" },
		"language": "en",
		"messages": {}
	});

	// Product identity comes from the frozen product descriptor
	// (`Generated/Freezes.rs`, sealed by the build's Lock), falling back to the
	// generated environment table when no freeze row exists. A frozen value
	// wins over the process environment, so the identity cannot drift at
	// launch.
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

		"appUriScheme": "mountain",

		"appLanguage": "en",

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

	Ok(json!({

		"autoStart": true,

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

			"appLanguage": "en",

			"appName": crate::TauriConfig::ProductName,

			"appRoot": DirectoryURL(&AppRoot)?,

			"appUriScheme": "mountain",

			"extensionDevelopmentLocationURI": [],

			"extensionLogLevel": [["info", "Default"]],

			"extensionTestsLocationURI": Value::Null,

			"globalStorageHome": DirectoryURL(&AppData.join(Common::Profile::Layout::GlobalStorageDir))?,

			"isExtensionDevelopmentDebug": false,

			"isExtensionTelemetryLoggingOnly": true,

			"workspaceStorageHome": DirectoryURL(&WorkSpaceStorage)?,

		},

		"extensions": ExtensionsDTO,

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

			"firstSessionDate": "2024-01-01T00:00:00.000Z",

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
