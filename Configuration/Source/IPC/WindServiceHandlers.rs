//! # LibraryMountain::IPC::WindServiceHandlers: Wind IPC handler dispatcher
//!
//! ## Contract
//!
//! - `mountain_ipc_invoke(ApplicationHandle:tauri::AppHandle, command:String,
//!   Arguments:Vec<serde_json::Value>) -> Result<serde_json::Value, String>`:
//!   forwards to `DispatchMatch::mountain_ipc_invoke` with no correlation id.
//! - `mountain_ipc_invoke_correlated(ApplicationHandle:tauri::AppHandle,
//!   command:String, Arguments:Vec<serde_json::Value>,
//!   CorrelationID:Option<String>) -> Result<serde_json::Value, String>`:
//!   forwards to `DispatchMatch::mountain_ipc_invoke` with `CorrelationID`.
//! - `register_wind_ipc_handlers(ApplicationHandle:&tauri::AppHandle) ->
//!   Result<(), String>`: forwards to
//!   `DispatchMatch::register_wind_ipc_handlers`.
//! - `MUST NOT` implement dispatch logic here; each wrapper makes one call to
//!   `DispatchMatch` (mechanism: body).
//!
//! ## Limits
//!
//! - Nothing at this level for the handler modules: the children own each
//!   handler.
//! - This file also owns the three forwarding wrappers above beside its 33
//!   handler module declarations (`Cocoon`, `Commands`, `Configuration`,
//!   `Debug`, `Diagnostic`, `Download`, `Encryption`, `Extension`,
//!   `ExtensionHost`, `ExtensionLock`, `Extensions`, `FileSystem`, `Git`,
//!   `History`, `Keybinding`, `Label`, `Lifecycle`, `ManagedSettings`, `Model`,
//!   `NativeDialog`, `NativeHost`, `Navigation`, `Notification`, `Output`,
//!   `Search`, `Sky`, `Storage`, `Terminal`, `Themes`, `UI`, `TreeView`,
//!   `Update`, `Workspaces`) plus `DispatchMatch` and `Utilities`.
//!
//! Cohesive mechanism: the three forwarding wrappers are the public entry
//! points that delegate to `DispatchMatch`; splitting them from the module
//! list would separate the dispatcher from its public facade.

pub mod Cocoon;

/// Shared channel-argument helpers (`Text`, `Id_Of`, `Name_Of`).
pub mod Arguments;

/// Checksum channel (`checksum:checksum` → SHA-256 hex).
pub mod Checksum;

pub mod Commands;

pub mod Configuration;

pub mod Debug;

/// `diagnostic:getBootMarks` - webview performance-mark round-trip.
pub mod Diagnostic;

/// `download:download` - fetch a URL to a local path.
pub mod Download;

pub mod Encryption;

pub mod Extension;

pub mod ExtensionHost;

pub mod ExtensionLock;

pub mod Extensions;

/// Default terminal per platform (`externalTerminal` channel).
pub mod ExternalTerminal;

pub mod FileSystem;

pub mod Git;

/// Grove service registry commands (`grove:registerService`, ...).
pub mod Grove;

pub mod History;

pub mod Keybinding;

/// Native keyboard layout (`keyboardLayout` channel).
pub mod KeyboardLayout;

pub mod Label;

pub mod Lifecycle;

/// Registered logger registry for `logger:registerLogger` /
/// `getRegisteredLoggers`.
pub mod LoggerRegistry;

pub mod ManagedSettings;

/// MCP management channels (`mcpManagement`, `mcpWorkbenchManagement`,
/// `mcpGalleryManifest`, `NativeMcpDiscoveryHelper`).
pub mod MCP;

pub mod Model;

pub mod NativeDialog;

pub mod NativeHost;

pub mod Navigation;

pub mod Notification;

pub mod Output;

/// Shared OS URI opener (`Open_Detached`, `Open_And_Wait`).
pub mod PlatformOpener;

/// Product channel (`product:getProductConfiguration`,
/// `product:getSystemVersion`).
pub mod Product;

pub mod Search;

/// HMAC-SHA256 signing channel (`sign`).
pub mod Sign;

pub mod Sky;

pub mod Storage;

/// Telemetry appender channels (`telemetryAppender`,
/// `customEndpointTelemetry`).
pub mod Telemetry;

/// Test result channel (`test`).
pub mod TestResults;

/// Browser view group channel (`browserViewGroup`).
pub mod BrowserViewGroup;

/// Extension gallery manifest channel (`extensionGalleryManifest`).
pub mod ExtensionGalleryManifest;

/// V8 inspector profiling channel (`v8InspectProfiling`).
pub mod V8InspectProfiling;

/// Diagnostics channel (`diagnostics`).
pub mod Diagnostics;

/// Language pack channel (`languagePacks`).
pub mod LanguagePacks;

/// Sky language-feature bridge (`language:provide*`, `language:prepareRename`).
pub mod LanguageFeatures;

/// Extension tips channel (`extensionTipsService`).
pub mod ExtensionTipsService;

/// Language detection channel (`languageDetection`).
pub mod LanguageDetection;

/// User data sync util channel (`userDataSyncUtil`).
pub mod UserDataSyncUtil;

/// Shared web content extractor channel (`sharedWebContentExtractor`).
pub mod SharedWebContentExtractor;

/// User data sync family (`userDataSync`, `userDataSyncAccount`,
/// `userDataSyncStoreManagement`, `userDataAutoSync`, `userDataSyncMachines`,
/// `IUserDataSyncResourceProviderService`).
pub mod UserDataSync;

/// Policy channel (`policy`).
pub mod Policy;

/// Utility process worker channel (`utilityProcessWorker`).
pub mod UtilityProcessWorker;

/// Process tunnel methods on the `process` channel.
pub mod ProcessTunnel;

/// Remote tunnel channel (`remoteTunnel`).
pub mod RemoteTunnel;

/// Playwright automation channel (`playwright`).
pub mod Playwright;

pub mod Terminal;

pub mod Themes;

pub mod UI;

pub mod TreeView;

pub mod Update;

/// URL handler channel (`urlHandler`).
pub mod URLHandler;

/// URL service channel (`url`: `open`, `create`, `registerHandler`).
pub mod URLService;

/// User data profiles channel (`userDataProfiles`).
pub mod UserDataProfiles;

/// Watcher channel options (`watcher`).
pub mod Watcher;

pub mod Workspaces;

pub mod DispatchMatch;

pub mod Utilities;

/// Main-process `webview` channel (find-in-frame forwarding).
pub mod Webview;

// Thin forwarding wrappers: all dispatch logic lives in DispatchMatch.rs.

/// Forwards a command to the main IPC dispatcher in `DispatchMatch`.
///
/// # Errors
///
/// Propagates the error returned by `DispatchMatch::mountain_ipc_invoke`.
pub async fn mountain_ipc_invoke(
	ApplicationHandle:tauri::AppHandle,

	command:String,

	Arguments:Vec<serde_json::Value>,
) -> Result<serde_json::Value, String> {
	DispatchMatch::mountain_ipc_invoke(
		ApplicationHandle,
		command,
		Arguments,
		None,
	)
	.await
}

/// Correlated entry point: forwards `command` and `CorrelationID` to
/// `DispatchMatch::mountain_ipc_invoke`.
///
/// `CorrelationID` is the `correlationID` that arrived as a sibling of
/// `method`/`params` on the wire; everything the request needs to be cancelled
/// keys off this id (see `IPC::Cancellation`).
///
/// # Errors
///
/// Propagates the error returned by `DispatchMatch::mountain_ipc_invoke`.
pub async fn mountain_ipc_invoke_correlated(
	ApplicationHandle:tauri::AppHandle,

	command:String,

	Arguments:Vec<serde_json::Value>,

	CorrelationID:Option<String>,
) -> Result<serde_json::Value, String> {
	DispatchMatch::mountain_ipc_invoke(
		ApplicationHandle,
		command,
		Arguments,
		CorrelationID,
	)
	.await
}

/// Forwards handler registration to `DispatchMatch`.
///
/// # Errors
///
/// Propagates the error returned by
/// `DispatchMatch::register_wind_ipc_handlers`.
pub fn register_wind_ipc_handlers(
	ApplicationHandle:&tauri::AppHandle,
) -> Result<(), String> {
	DispatchMatch::register_wind_ipc_handlers(ApplicationHandle)
}
