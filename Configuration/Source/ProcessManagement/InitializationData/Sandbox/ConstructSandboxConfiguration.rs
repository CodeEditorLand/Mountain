//! # LibraryMountain::ProcessManagement::InitializationData::Sandbox::ConstructSandboxConfiguration: ISandboxConfiguration builder
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <ApplicationState>) -> Result<Value,
//!   Error_Common::Enum>`: builds the `ISandboxConfiguration` payload for Sky
//!   (host paths, platform/arch mapping, versions, machine/session ids, user
//!   env, storage paths, profiles, product configuration, `appLanguage` from
//!   `GetLanguage`/`locale`, `appUriScheme` from `ProductURLProtocol`,
//!   `accessibilitySupport` from `SandboxAccessibilitySupport`).
//! - `MUST` read `userDataDir`, `homeDir`, `tmpDir` and `logsPath` from the one
//!   typed host descriptor `EnvironmentDescriptor::Resolve` (the same
//!   resolution `GetEnvironmentPaths` serializes for Wind and
//!   `ConstructExtensionHostInitializationData` carries as `landEnvironment`
//!   for Cocoon) instead of resolving each path separately.
//! - `MUST` project the launch-scoped `--DisableExtension` and
//!   `--EnableProposedAPI` identifier lists as top-level `disable-extension` /
//!   `enable-proposed-api` arrays (Wind forwards them into the workbench window
//!   configuration as argv for this launch only; empty when unset).
//! - `MUST` project the launch-scoped `--extensionDevelopmentPath`,
//!   `--extensionDevelopmentKind`, `--extensionTestsPath`,
//!   `--extensionEnvironment` and `--debugId` values as top-level
//!   `extensionDevelopmentPath` (`string[]`, `null` when unset),
//!   `extensionDevelopmentKind` (`string[]`, `null` when unset),
//!   `extensionTestsPath` (`string`, `null` when unset), `extensionEnvironment`
//!   (`string`, `null` when unset) and `debugId` (`string`, `null` when unset)
//!   window-configuration args matching upstream `NativeParsedArgs`; Wind
//!   forwards them so the stock workbench's `NativeWorkbenchEnvironmentService`
//!   reads `isExtensionDevelopment`, `extensionDevelopmentKind`,
//!   `extensionTestsLocationURI` and the extension-host debug parameters and
//!   runs the extension test runner.
//! - Refuses unresolvable host directories, paths or URLs by returning
//!   `Error_Common::Enum::ConfigurationLoad` (mechanism: `Result` and `?`).
//! - Refuses a workspace-identifier error from `ApplicationState` by
//!   propagating it (mechanism: `Result` and `?`).
//!
//! ## Limits
//!
//! - Does not guarantee `logsPath` exists; directory creation is best-effort
//!   and a failure is logged as a warning.
//! - Does not guarantee the generated machine ID was persisted; write and
//!   directory failures are logged and the ID is still returned.

/// Constructs the `ISandboxConfiguration` payload needed by the `Sky` frontend.
///
/// # Errors
///
/// Returns `Error_Common::Enum::ConfigurationLoad` when a host directory cannot
/// be resolved or the workspace identifier fails.
pub async fn Fn(
	ApplicationHandle: &AppHandle<Wry>,

	ApplicationState: &Arc<ApplicationState>,
) -> Result<Value, Error_Common::ErrorCommon> {
	dev_log!(
		"cocoon",
		"[InitializationData] Constructing ISandboxConfiguration for Sky."
	);

	let PathResolver = ApplicationHandle.path();

	let AppRootURI = PathResolver.resource_dir().map_err(|Error| {
		Error_Common::ErrorCommon::ConfigurationLoad {
			Description: format!(
				"Failed to resolve resource directory (app root): {}",
				Error
			),
		}
	})?;

	// One typed host descriptor for every path the sandbox configuration
	// carries: userDataDir, homeDir, tmpDir and the session logsPath come from
	// the same resolution Wind reads through `GetEnvironmentPaths` and Cocoon
	// receives as `landEnvironment`, never from separate lookups here.
	let ScanPaths = ApplicationState.Extension.Registry.GetExtensionScanPaths();

	let EnvironmentDescriptor = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::EnvironmentDescriptor::Resolve::Fn(
		&ApplicationHandle,

		&ScanPaths,
	)
	.map_err(|Error| Error_Common::ErrorCommon::ConfigurationLoad { Description:Error })?;

	let AppDataDir =
		std::path::PathBuf::from(&EnvironmentDescriptor.user_data_dir);

	let HomeDir = std::path::PathBuf::from(&EnvironmentDescriptor.home_dir);

	let TmpDir = std::path::PathBuf::from(&EnvironmentDescriptor.tmp_dir);

	let BackupPath = AppDataDir
		.join("Backups")
		.join(ApplicationState.GetWorkSpaceIdentifier()?);

	// `logsPath` is a required field of `ISandboxConfiguration`. VS Code reads
	// it via `NativeWorkbenchEnvironmentService.logsHome` →
	// `URI.file(logsPath)`. Missing it leaves logsPath=undefined →
	// URI.file(undefined).fsPath=undefined → path.join(undefined,"...") →
	// "The path argument must be of type string". `EnvironmentDescriptor`
	// already creates `<logsPath>/window1` best-effort, so the session log
	// tree is the same one Mountain's dev log and Cocoon's logsLocation use.
	let LogsPath = std::path::PathBuf::from(&EnvironmentDescriptor.logs_path);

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

	let Node = crate::ProcessManagement::NodeResolver::Resolve::ResolveNodeBinary::Fn::Fn(
		ApplicationHandle,
	);

	let Versions = json!({
		// The actual system webview version
		"chrome": tauri::webview_version().unwrap_or_else(|_| "unknown".to_string()),

		// Explicitly signal we are not in Electron
		"electron": "0.0.0-tauri",

		"mountain": ApplicationHandle.package_info().version.to_string(),

		// The resolved Node binary the extension host runs on
		"node": crate::ProcessManagement::NodeResolver::Support::QueryNodeVersion::Fn(
			&Node.Path,
		)
		.map(|Each| Each.trim_start_matches('v').to_string())
		.unwrap_or_else(|| "unknown".to_string())
	});

	// Load or generate persistent machine ID
	let machine_id =
		super::super::Identity::GetOrGenerateMachineID::Fn(&AppDataDir).await;

	// Build the `profiles` section outside the main `json!` call to avoid
	// exceeding the macro's recursion limit (default 64). Each nested json!
	// call here is shallow enough to compile without issue.
	let UserProfile = AppDataDir.join(Storage::UserDir::Const);

	// Helper closure: build a URI payload object for a filesystem
	// path. `file::Fn` puts the path in URI form (Windows drive paths
	// become `/C:/...`, UNC hosts go to `authority`), which `URI.revive` on
	// the extension-host side expects.
	let FileURI = |P: std::path::PathBuf| -> serde_json::Value {
		crate::VSCode::base::common::uri::URI::file::Fn(P.to_string_lossy())
	};

	// Every default-profile resource path comes from `Common::Profile::Layout`.
	let mut DefaultProfileMap = serde_json::Map::new();

	for (Key, Path) in Table::Resources::Const {
		DefaultProfileMap
			.insert((*Key).to_string(), FileURI(AppDataDir.join(Path)));
	}

	DefaultProfileMap
		.insert("id".to_string(), json!(Storage::DefaultProfileID::Const));

	DefaultProfileMap.insert("isDefault".to_string(), json!(true));

	DefaultProfileMap
		.insert("location".to_string(), FileURI(UserProfile.clone()));

	DefaultProfileMap
		.insert("name".to_string(), json!(Storage::DefaultProfileName::Const));

	let DefaultProfile = Value::Object(DefaultProfileMap);

	let ProfilesSection = json!({
		"all": [DefaultProfile.clone()],
		"home": FileURI(AppDataDir.join(Storage::ProfilesDir::Const)),
		"profile": DefaultProfile
	});

	// Pre-build other nested sections that contribute heavily to the token
	// count of the outer json! call and could push it past the limit.
	let NLSSection = json!({
		"availableLanguages": super::SandboxAvailableLanguages::Fn(ApplicationState.as_ref()),
		"language": super::SandboxLanguage::Fn(ApplicationState.as_ref()),
		"messages": []
	});

	// Product identity comes from the frozen product descriptor
	// (`Generated/Rest/Freezes.rs`, sealed by the build's Lock) through the one
	// ProductRouter identity owner, with the runtime `Product*` override and
	// the generated `BuildInfo`/`ProductIdentity` constants as explicit
	// fallbacks. A frozen value wins over the process environment, so the
	// identity cannot drift at launch.
	let Product = |Field: &str| {
		crate::IPC::WindServiceHandlers::Shared::Product::ProductRouter::Identity::Frozen(Field)
			.unwrap_or_default()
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
		"applicationName": Product("applicationName"),
		"dataFolderName": Product("dataFolderName"),
		"embedderIdentifier": Product("embedderIdentifier"),
		"nameLong": Product("nameLong"),
		"nameShort": Product("nameShort"),
		"sharedDataFolderName": Product("sharedDataFolderName"),
		"version": Product("version"),
	});

	let mut UserEnvironment = Hosted::Environment::Read::Vars()
		.into_iter()
		.collect::<BBTreeMap<_, _>>();

	let LaunchOverrides = crate::CLI::LaunchOverrides::Get();

	if LaunchOverrides.DisableExtensions {
		UserEnvironment
			.insert("DisableExtensions".to_string(), "1".to_string());
	}

	Ok(json!({
		"VSCODE_CWD": M!(env::current_dir() |> Default).to_string_lossy(),

		"accessibilitySupport": super::SandboxAccessibilitySupport::Fn(),

		"appHost": "desktop",

		"appLanguage": super::SandboxLanguage::Fn(ApplicationState.as_ref()),

		"appName": ApplicationHandle.package_info().name.clone(),

		// `INativeWindowConfiguration.appRoot` - plain OS filesystem path.
		// VS Code's `AbstractNativeEnvironmentService.appRoot` returns this
		// string directly and passes it to `path.join(appRoot, ...)`.
		// Previously sent as a `file://` URL which caused `URI.file(fileUrl)`
		// to construct a URI with path `/file:///...` (double-scheme), making
		// every downstream `path.join` operate on a malformed base.
		"appRoot": AppRootURI.to_string_lossy(),

		"appUriScheme": crate::Environment::MountainEnvironment::EnvironmentProvider::Identity::ResolveURIScheme::Fn(),

		"arch": Arch,

		"autoDetectHighContrast": true,

		"backupPath": BackupPath.to_string_lossy(),

		// `ISandboxConfiguration.codeCachePath` - read without a null-guard
		// by the bundled workbench's V8 code-cache loader.
		"codeCachePath": AppDataDir.join("code-cache").to_string_lossy(),

		"colorScheme": { "dark": false, "highContrast": false },

		"debugId": LaunchOverrides
			.DebugId
			.as_ref()
			.map(|Text| Value::String(Text.clone())),

		"devDeviceId": "",

		// Per-extension launch grants: Wind forwards them as the workbench's
		// `disable-extension` / `enable-proposed-api` window-configuration
		// arrays for this launch only (never persisted). Empty when unset.
		"disable-extension": LaunchOverrides.DisableExtension.clone(),

		"enable-proposed-api": LaunchOverrides.EnableProposedAPI.clone(),

		"execPath": M!(env::current_exe() |> Default).to_string_lossy(),

		"extensionDevelopmentKind": match LaunchOverrides.ExtensionDevelopmentKind.is_empty() {
			true => Value::Null,

			false => Value::Array(
				LaunchOverrides
					.ExtensionDevelopmentKind
					.iter()
					.map(|Kind| Value::String(Kind.clone()))
					.collect(),
			),
		},

		// Extension development/test launch args: upstream NativeParsedArgs
		// spells the development path as `string[]` and the tests path as a
		// string; `null` when unset so `isExtensionDevelopment` stays false.
		// `--extensionDevelopmentPath` is repeatable, so the list is projected
		// whole; `--extensionDevelopmentKind` carries one kind per path.
		"extensionDevelopmentPath": match LaunchOverrides.ExtensionDevelopmentPath.is_empty() {
			true => Value::Null,

			false => Value::Array(
				LaunchOverrides
					.ExtensionDevelopmentPath
					.iter()
					.map(|Path| Value::String(Path.to_string_lossy().into_owned()))
					.collect(),
			),
		},

		// Upstream `--extensionEnvironment` and `--debugId`: the extension-host
		// debug environment map and identifier, projected as the raw values Wind
		// forwards to the workbench window configuration (`NativeWorkbench
		// EnvironmentService` reads them through `args`). `null` when unset.
		"extensionEnvironment": LaunchOverrides
			.ExtensionEnvironment
			.as_ref()
			.map(|Text| Value::String(Text.clone())),

		"extensionTestsPath": LaunchOverrides
			.ExtensionTestsPath
			.as_ref()
			.map(|Path| Path.to_string_lossy().into_owned()),

		// Plain OS paths for all home/data/tmp/backup.
		// VS Code wraps these in `URI.file(path)` and `path.join(path, ...)`;
		// both require a real filesystem path, not a `file://` URL string.
		"homeDir": HomeDir.to_string_lossy(),

		"isInitialStartup": false,

		"isPortable": false,

		"logLevel": log::max_level() as i32,

		"loggers": [],

		"logsPath": LogsPath.to_string_lossy(),

		// Persistent machine ID loaded from or written to `machine-id.txt` in
		// the app data directory.
		"machineId": machine_id,

		"mainPID": std::process::id(),

		"nls": NLSSection,

		"os": OSSection,
		// Required non-optional fields in INativeWindowConfiguration.
		// Missing these causes crashes in NativeWorkbenchEnvironmentService getters
		// that access them without null-checks.
		"perfMarks": [],
		"platform": Platform,
		// Pre-built above to keep this json! call under the macro recursion
		// limit.
		"productConfiguration": (match crate::IPC::WindServiceHandlers::Shared::Utilities::Path::ApplicationRoot::Get::Fn()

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
	}),

		// Pre-built outside json! to avoid macro recursion limit (see above).
		"profiles": ProfilesSection,

		"resourcesPath": M!(PathResolver.resource_dir() |> Default).to_string_lossy(),

		"sessionId": super::super::Identity::SessionID::Fn(),

		// Required non-optional fields added defensively to avoid future
		// workbench crashes on properties accessed without null-checks.
		"sqmId": "",

		"tmpDir": TmpDir.to_string_lossy(),

		"userDataDir": AppDataDir.to_string_lossy(),

		"userEnv": UserEnvironment,
		"versions": Versions,
		// During rapid startup/restart the "main" webview window may not
		// exist yet; fall back to its known label instead of panicking.
		"windowId": ApplicationHandle
			.get_webview_window("main")
			.map(|Window| Window.label().to_string())
			.unwrap_or_else(|| "main".to_string()),
	}))
}

use std::{env, sync::Arc};

use Common::{
	Error::Common as Error_Common,
	Profile::Layout::{Storage, Table},
};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager, Wry};
use bbtree::unsync::BBTreeMap;

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	dev_log,
};
