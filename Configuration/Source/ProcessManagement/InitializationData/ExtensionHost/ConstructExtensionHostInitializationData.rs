//! # LibraryMountain::ProcessManagement::InitializationData::ExtensionHost::ConstructExtensionHostInitializationData: IExtensionHostInitData builder
//!
//! ## Contract
//!
//! - `Fn(<Environment>) -> Result<Value, Error_Common::Enum>`: builds the
//!   `IExtensionHostInitData` payload for Cocoon (environment URLs, resolved
//!   `appLanguage`/`appUriScheme`, enabled extensions, workspace folders,
//!   telemetry ids and version/quality/commit), including `landConfiguration`
//!   and `loggers` (the empty logger-resource list the vanilla
//!   `ExtHostLoggerService` maps over at construction; omitting it crashes the
//!   extension host with "Cannot read properties of undefined (reading 'map')")
//!   and `logLevel` mapped from Rust's `log::LevelFilter` to the vanilla
//!   `LogLevel` enum (a direct cast would report Debug as Warning); resolves
//!   language/URI scheme before return.
//! - The `environment` block seeds `shell` (the `env.shell` terminal-profile
//!   resolution with `SHELL`/`COMSPEC` fallback), `isNewAppInstall` (through
//!   the local `IsNewAppInstallAt` storage-marker helper: `true` until the
//!   profile's `User/globalStorage/storage.json` exists) and `isPortable:
//!   false` so the extension host's `env` namespace no longer falls back to
//!   synthesized defaults. `environment.isNewAppInstall` is distinct from the
//!   extension API `env.isNewAppInstall` surface: vanilla computes that value
//!   from `telemetryInfo.firstSessionDate` (the fixed `FirstSessionDate` seed),
//!   so the `VSCodeAPI/env/isNewAppInstall` tile is `false`.
//! - The `environment` block carries the CLI launch flags:
//!   `extensionDevelopmentLocationURI` from the repeatable
//!   `--extensionDevelopmentPath` occurrence list (one URI per path, empty when
//!   unset), `extensionTestsLocationURI` from `--ExtensionTestsPath` (`null`
//!   when unset), and `isExtensionDevelopmentDebug` when an extension-host
//!   inspector binding (`--InspectExtensions` / `--InspectBreakExtensions`) was
//!   requested. Upstream `IEnvironment` has no `extensionDevelopmentKind`,
//!   `extensionEnvironment` or `debugId` field; the stock workbench reads those
//!   from its own argv, so they are not part of the extension-host init
//!   payload.
//! - The `remote` block mirrors upstream's local extension host init data
//!   (`localProcessExtensionHost.ts`): `authority` is
//!   `Environment::Workspace::RemoteAuthority::Authority` (`null` when no
//!   remote authority is configured), `connectionData` is `null` and `isRemote`
//!   is `false` because Cocoon is the local UI extension host. The stock
//!   extension host derives `vscode.env.remoteName`
//!   (`getRemoteName(authority)`) and `vscode.env.remoteAuthority` from
//!   `remote.authority`; Mountain supplies the authority only and does not
//!   reimplement the env namespace in Rust.
//! - `MUST` reuse one session ID and one cached machine ID across both
//!   payloads.
//! - `MUST` derive `logsLocation`, `environment.globalStorageHome` and
//!   `environment.workspaceStorageHome` from the one typed
//!   `LandEnvironmentDescriptor` (`EnvironmentDescriptor::Resolve`): logs from
//!   its `logsPath` (same session path as `Mountain.dev.log` and VS Code's
//!   window logs), storage from its `userDataDir` joined with
//!   `Common::Profile::Layout::Storage::{GlobalStorageDir,WorkspaceStorageDir}`
//!   (mechanism: one resolver call; no separate `app_log_dir`). The descriptor
//!   is also emitted as `landEnvironment` so Cocoon can consume the host paths
//!   from `LAND_INIT_DATA_FILE`.
//! - Refuses unresolvable host directories, paths or URLs by returning
//!   `Error_Common::Enum::ConfigurationLoad` (mechanism: `Result` and `?`).
//! - Refuses a workspace-identifier error from `ApplicationState` by
//!   propagating it (mechanism: `Result` and `?`).
//!
//! ## Limits
//!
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

/// Constructs the `IExtensionHostInitData` payload sent to `Cocoon`.
///
/// # Errors
///
/// Returns `Error_Common::Enum::ConfigurationLoad` when AppRoot, app data, log
/// directory or a directory URL cannot be resolved, and propagates extension
/// or workspace provider errors.
pub async fn Fn(
	Environment: &MountainEnvironment,
) -> Result<Value, Error_Common::ErrorCommon> {
	dev_log!(
		"cocoon",
		"[InitializationData] Constructing IExtensionHostInitData for Cocoon."
	);

	let ApplicationState = &Environment.ApplicationState;

	let ApplicationHandle = &Environment.ApplicationHandle;

	let ExtensionManagementProvider: Arc<
		dyn ExtensionManagement::ContractExtensionManagement,
	> = Environment.Require();

	let ExtensionsDTO = ExtensionManagementProvider.GetExtensions().await?;

	// Disabled extensions stay in the scanned list (the workbench must list
	// them so the user can enable them again) but are left out of the host's
	// registry, so startup activation events cannot reach them.
	let Disabled = crate::ExtensionManagement::Enablement::Query::Disabled::Fn(
		Environment,
	);

	let ExtensionsDTO: Vec<Value> = ExtensionsDTO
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
	// its registries without crashing on `allExtensions.forEach`. Each DTO
	// already carries the normalized `Hosted::ExtensionManifest` rows:
	// `contributionRows.activationEvents` is the declared + implicit union
	// (including `onTerminalProfile:*`, `onCommand:*`, ...), so Cocoon never
	// re-derives activation events from raw `contributes`.
	let ActivationEvents: Value = {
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

			Map.insert(
				Identifier.to_lowercase(),
				Value::Array(
					Each.get("contributionRows")
						.and_then(|Rows| Rows.get("activationEvents"))
						.and_then(Value::as_array)
						.or_else(|| {
							Each.get("activationEvents")
								.and_then(Value::as_array)
						})
						.cloned()
						.unwrap_or_default(),
				),
			);
		}

		Value::Object(Map)
	};

	let MyExtensions: Vec<Value> = ExtensionsDTO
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

	crate::ExtensionManagement::Enablement::Delta::Remember::Fn(Environment);

	let WorkspaceProvider: Arc<
		dyn Workspace::Provider::WorkspaceProviderTrait,
	> = Environment.Require();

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
		let FoldersWire: Vec<Value> = Guard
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
			Defaults::Workspace.Json()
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
			Error_Common::ErrorCommon::ConfigurationLoad {
				Description: "Could not resolve AppRoot from resource_dir, \
				             ../Resources, or ../../../Sky/Target"
					.to_string(),
			}
		})?;

	// One typed host descriptor for every extension-host path: logs and
	// storage come from the same resolution `GetEnvironmentPaths` serializes
	// for Wind, so Cocoon and the renderer share one session log tree and one
	// profile root (never a separate Tauri `app_log_dir`).
	let ScanPaths = ApplicationState.Extension.Registry.GetExtensionScanPaths();

	let EnvironmentDescriptor = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::EnvironmentDescriptor::Resolve::Fn(
		ApplicationHandle,

		&ScanPaths,
	)
	.map_err(|Error| {
		Error_Common::ErrorCommon::ConfigurationLoad { Description:Error }
	})?;

	let AppData =
		std::path::PathBuf::from(&EnvironmentDescriptor.user_data_dir);

	let LogsLocation =
		std::path::PathBuf::from(&EnvironmentDescriptor.logs_path);

	let WorkSpaceStorage = AppData.join(Storage::WorkspaceStorageDir::Const);

	// `URL::from_directory_path` fails on relative paths (common in dev
	// launches); propagate as ConfigurationLoad instead of panicking.
	let DirectoryURL =
		|Path:&std::path::Path| -> Result<url::Url, Error_Common::ErrorCommon> {
			url::Url::from_directory_path(Path).map_err(|()| {
				Error_Common::ErrorCommon::ConfigurationLoad {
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
		super::super::Configuration::ConstructConfigurationInitializationData::Fn(Environment)
			.await;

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
		.or_else(|| {
			Hosted::Environment::Read::String("SHELL")
				.filter(|Text| !Text.is_empty())
		})
		.or_else(|| {
			Hosted::Environment::Read::String("COMSPEC")
				.filter(|Text| !Text.is_empty())
		})
		.unwrap_or_default();

	let IsNewAppInstall =
		super::super::Identity::IsNewAppInstallAt::Fn(&AppData);

	// CLI launch flags the extension host reads from its init data: a
	// `--extensionDevelopmentPath` makes the dev extension a development
	// location, `--ExtensionTestsPath` names the test runner entry, and an
	// inspector binding marks the host as development-debug.
	let LaunchOverridesRef = crate::CLI::LaunchOverrides::Get();

	let ExtensionDevelopmentLocations: Vec<Value> = LaunchOverridesRef
		.ExtensionDevelopmentPath
		.iter()
		.map(|Path| {
			crate::VSCode::base::common::uri::URI::file::Fn(
				Path.to_string_lossy(),
			)
		})
		.collect();

	let ExtensionTestsLocation: Value = LaunchOverridesRef
		.ExtensionTestsPath
		.as_ref()
		.map(|Path| {
			crate::VSCode::base::common::uri::URI::file::Fn(
				Path.to_string_lossy(),
			)
		})
		.unwrap_or(Value::Null);

	let IsExtensionDevelopmentDebug =
		LaunchOverridesRef.InspectExtensions.is_some();

	Ok(json!({

		// Cocoon's `Drive` calls `$startExtensionHost` itself; a true value
		// would auto-start and make that explicit call throw
		// "Extension host is already started!".
		"autoStart": Defaults::Auto_Start,

		// Product version, commit and quality resolve through the one
		// ProductRouter identity owner (`Identity::Resolve`: runtime `Product*`
		// override first, then the frozen product descriptor, then the generated
		// `BuildInfo`/`ProductIdentity` constant). `Tauri's
		// package_info().version` reads tauri.conf.json, which still carries a
		// placeholder "0.0.1" - not trusted for extension compat checks. The
		// resolved version is the canonical value shared with Wind and Cocoon.
		"commit": crate::IPC::WindServiceHandlers::Shared::Product::ProductRouter::Identity::Resolve("commit")
			.unwrap_or_else(|| String::from(Defaults::Commit)),

		"consoleForward": { "includeStack": true, "logNative": true },

		"environment": {

			"appHost": "desktop",

			"appLanguage": super::ExtensionHostLanguage::Fn(Environment).await,

			"appName": crate::TauriConfig::ProductName,

			"appRoot": DirectoryURL(&AppRoot)?,

			"appUriScheme": crate::Environment::MountainEnvironment::EnvironmentProvider::Identity::ResolveURIScheme::Fn(),

			"extensionDevelopmentLocationURI": ExtensionDevelopmentLocations,

			"extensionLogLevel": [["info", "Default"]],

			"extensionTestsLocationURI": ExtensionTestsLocation,

			"globalStorageHome": DirectoryURL(&AppData.join(Storage::GlobalStorageDir::Const))?,

			"isExtensionDevelopmentDebug": IsExtensionDevelopmentDebug,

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

		// The typed host descriptor (same schema Wind consumes through
		// `GetEnvironmentPaths`) so Cocoon can consume the host paths from the
		// init-data file instead of synthesizing its own.
		"landEnvironment": EnvironmentDescriptor,

		"logLevel": ExtHostLogLevel(),

		// Vanilla `ExtHostLoggerService` constructs with
		// `initData.loggers.map(...)`; an absent field throws before the
		// extension host registers any actor. Empty = no pre-existing logger
		// resources; `$createLogger` still reaches Cocoon's logger proxy.
		"loggers": [],

		"logsLocation": DirectoryURL(&LogsLocation)?,

		"parentPID": std::process::id(),

		"quality": crate::IPC::WindServiceHandlers::Shared::Product::ProductRouter::Identity::Resolve("quality")
			.unwrap_or_else(|| String::from("development")),

		"remote": {

			"authority": match crate::Environment::Workspace::RemoteAuthority::Authority::Fn() {
				Some(Authority) => Value::String(Authority),

				None => Value::Null,
			},

			"connectionData": Value::Null,

			"isRemote": Defaults::Remote_Is_Remote,

		},

		"telemetryInfo": {

			"firstSessionDate": super::super::Identity::FirstSessionDate::Const,

			"machineId": super::super::Identity::GetOrGenerateMachineID::Fn(&AppData).await,

			"msftInternal": false,

			"sessionId": super::super::Identity::SessionID::Fn()
		},

		// UIKind.Desktop
		"uiKind": Defaults::Ui_Kind,

		"version": crate::IPC::WindServiceHandlers::Shared::Product::ProductRouter::Identity::Resolve("version")
			.unwrap_or_else(|| ApplicationHandle.package_info().version.to_string()),

		"workspace": WorkSpaceDTO,
	}))
}

/// Maps Mountain's `log::LevelFilter` ordering (Off, Error, Warn, Info,
/// Debug, Trace) to the vanilla ext host `LogLevel` enum (Off=0, Trace=1,
/// Debug=2, Info=3, Warning=4, Error=5). A direct cast inverts every level
/// except Off and Info: a debug build's Rust `Debug` (4) would reach the ext
/// host as `Warning`, suppressing extension Info/Debug/Trace logs.
fn ExtHostLogLevel() -> i32 {
	match log::max_level() {
		log::LevelFilter::Off => 0,

		log::LevelFilter::Error => 5,

		log::LevelFilter::Warn => 4,

		log::LevelFilter::Info => Defaults::Log_Level,

		log::LevelFilter::Debug => 2,

		log::LevelFilter::Trace => 1,
	}
}

use std::sync::Arc;

use Common::Domain::InitData::Defaults;

use Common::{
	Environment::{
		Requires::EnvironmentRequires as _,
		Values::EnvironmentValues as _,
	},
	Error::Common as Error_Common,
	ExtensionManagement,
	ExtensionManagement::ContractExtensionManagement as _,
	Profile::Layout::Storage,
	Workspace,
	Workspace::Provider::WorkspaceProviderTrait as _,
};
use serde_json::{Value, json};
use tauri::Manager;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
