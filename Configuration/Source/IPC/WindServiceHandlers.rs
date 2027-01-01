//! # LibraryMountain::IPC::WindServiceHandlers: Wind IPC handler dispatcher
//!
//! ## Contract
//!
//! - `Entry::MountainIPCInvoke::Fn(ApplicationHandle:tauri::AppHandle,
//!   command:String, Arguments:Vec<serde_json::Value>) ->
//!   Result<serde_json::Value, String>`: forwards to
//!   `DispatchMatch::mountain_ipc_invoke` with no correlation id.
//! - `Entry::MountainIPCInvokeCorrelated::Fn(ApplicationHandle:
//!   tauri::AppHandle, command:String, Arguments:Vec<serde_json::Value>,
//!   CorrelationID:Option<String>) -> Result<serde_json::Value, String>`:
//!   forwards to `DispatchMatch::mountain_ipc_invoke` with `CorrelationID`.
//! - `Entry::RegisterWindIPCHandlers::Fn(ApplicationHandle:&tauri::AppHandle)
//!   -> Result<(), String>`: forwards to
//!   `DispatchMatch::register_wind_ipc_handlers`.
//! - `MUST NOT` implement dispatch logic here; the entry wrappers make one call
//!   to `DispatchMatch` (mechanism: body).
//!
//! ## Limits
//!
//! - Nothing at this level for the handler categories: the children own each
//!   handler.
//! - This file is the schema index for the handler categories: `Entry` (public
//!   forwarding wrappers), `Dispatch` (shared channel plumbing), `Shared`
//!   (shared utilities and services), `Native` (native OS handlers), `Process`
//!   (process and tunnel channels), `Editor` (workbench editor channels),
//!   `Workspace` (workbench workspace channels), `ExtensionManagement`
//!   (extension and language channels), `GitHub` (GitHub service and
//!   credential channels), `LocalTranscription` (local transcription channel),
//!   `LanguageModelEndpoint` (the out-of-box model-endpoint channel),
//!   `UserData` (user-data and update channels), `Telemetry` (telemetry and
//!   diagnostics channels) and `SourceControl` (source-control and debug
//!   channels), plus the
//!   `DispatchMatch` routing table.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod DispatchMatch;

pub mod Entry;

pub mod Dispatch;

pub mod Shared;

pub mod Native;

pub mod Process;

pub mod Editor;

pub mod Workspace;

pub mod ExtensionManagement;

pub mod GitHub;

pub mod LocalTranscription;

pub mod LanguageModelEndpoint;

pub mod UserData;

pub mod Telemetry;

pub mod SourceControl;
