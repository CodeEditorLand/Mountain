//! # LibraryMountain::IPC::ChannelServer::Registry: vanilla channel to Mountain dispatch
//!
//! ## Contract
//!
//! - `CHANNELS`: sorted `(vanilla channel, Mountain IPC prefix)` table. The
//!   vanilla `localFilesystem` channel maps to Mountain's `file` prefix, the
//!   `diagnostics` channel to `diagnostic`; every other channel keeps its name.
//! - `Prefix(Channel) -> Option<&'static str>`: the Mountain prefix, or `None`
//!   for an unregistered channel.
//! - `Method(Channel, Command) -> Option<String>`: `"{prefix}:{command}"`.
//! - `Call(Transport, Channel, Command, Arg) -> Result<Reply, String>`:
//!   - `storage` -> `StorageChannel::Call` (vanilla command names, two-scope
//!     provider), returning its `Value` plus the `onDidChangeStorage` change
//!     list as `Published` events;
//!   - every mapped channel -> `dispatch_renderer_method(Transport,
//!     "{prefix}:{command}", Arguments, None)` where `Arguments` is `Arg` when
//!     it is an array, `[]` when `null`/`undefined`, `[Arg]` otherwise;
//!   - unmapped channel -> `Err("Unknown channel: <channel>")`.
//! - `Transport: &dyn RendererTransport`: the channel path carries the
//!   transport, not a Tauri handle; `Registry` never names `tauri`.
//! - `Reply { Value, Events }` / `Published { Channel, Event, Data }`: the JSON
//!   reply and the server-pushed channel events to publish after it.
//! - `Has_Channel(Channel) -> bool`.
//! - `MUST` refuse unknown channels and unmapped methods explicitly - never a
//!   silent `null` (mechanism: `Result`/`Err`).
//!
//! ## Limits
//!
//! - Does not implement channels whose Mountain prefix has no handler yet;
//!   `mountain_ipc_invoke` returns its `Unhandled` error, which surfaces as a
//!   `PromiseError` frame (`Method not found` on the renderer).
//! - Command names pass through unchanged; only `storage` translates vanilla
//!   names (`getValue`, `updateItems`, ...).
//! - `onDidChangeStorage` is emitted only for writes made through this channel.

use serde_json::Value;

use crate::Transport::RendererAdapter::{
	RendererTransport,
	dispatch_renderer_method,
};
use super::StorageChannel;

/// Sorted `(vanilla channel, Mountain IPC prefix)` mapping.
pub const CHANNELS:[(&str, &str); 76] = [
	(
		"IUserDataSyncResourceProviderService",
		"IUserDataSyncResourceProviderService",
	),
	("NativeMcpDiscoveryHelper", "NativeMcpDiscoveryHelper"),
	("auth", "auth"),
	("browserViewGroup", "browserViewGroup"),
	("configuration", "configuration"),
	("customEndpointTelemetry", "customEndpointTelemetry"),
	("debug", "debug"),
	("diagnostics", "diagnostics"),
	("download", "download"),
	("encryption", "encryption"),
	("extensionGalleryManifest", "extensionGalleryManifest"),
	("extensionHostStarter", "extensionHostStarter"),
	("extensionLock", "extensionLock"),
	("extensionTipsService", "extensionTipsService"),
	("extensionhostdebugservice", "extensionhostdebugservice"),
	("extensions", "extensions"),
	("fileManagedSettings", "fileManagedSettings"),
	("git", "git"),
	("history", "history"),
	("keybinding", "keybinding"),
	("keyboardLayout", "keyboardLayout"),
	("label", "label"),
	("language", "language"),
	("languageDetection", "languageDetection"),
	("languagePacks", "languagePacks"),
	("languages", "languages"),
	("launch", "launch"),
	("lifecycle", "lifecycle"),
	("localFilesystem", "file"),
	("localPty", "localPty"),
	("logger", "logger"),
	("mcpGalleryManifest", "mcpGalleryManifest"),
	("mcpGateway", "mcpGateway"),
	("mcpManagement", "mcpManagement"),
	("mcpWorkbenchManagement", "mcpWorkbenchManagement"),
	("menubar", "menubar"),
	("model", "model"),
	("nativeHost", "nativeHost"),
	("nativeManagedSettings", "nativeManagedSettings"),
	("notification", "notification"),
	("output", "output"),
	("playwright", "playwright"),
	("policy", "policy"),
	("process", "process"),
	("profileStorageListener", "profileStorageListener"),
	("remoteTunnel", "remoteTunnel"),
	("remoteextensionsenvironment", "remoteextensionsenvironment"),
	("request", "request"),
	("search", "search"),
	("sharedWebContentExtractor", "sharedWebContentExtractor"),
	("sign", "sign"),
	("storage", "storage"),
	("tasks", "tasks"),
	("telemetry", "telemetry"),
	("telemetryAppender", "telemetryAppender"),
	("terminal", "terminal"),
	("test", "test"),
	("text", "text"),
	("textFile", "textFile"),
	("themes", "themes"),
	("tree", "tree"),
	("update", "update"),
	("url", "url"),
	("urlHandler", "urlHandler"),
	("userDataAutoSync", "userDataAutoSync"),
	("userDataProfiles", "userDataProfiles"),
	("userDataSync", "userDataSync"),
	("userDataSyncAccount", "userDataSyncAccount"),
	("userDataSyncMachines", "userDataSyncMachines"),
	("userDataSyncStoreManagement", "userDataSyncStoreManagement"),
	("userDataSyncUtil", "userDataSyncUtil"),
	("utilityProcessWorker", "utilityProcessWorker"),
	("v8InspectProfiling", "v8InspectProfiling"),
	("watcher", "watcher"),
	("webview", "webview"),
	("workspaces", "workspaces"),
];

/// Channels the vanilla workbench requests that Mountain does not serve and
/// that are not renderer-registered; empty now that `webview` and
/// `profileStorageListener` are served.
pub const KNOWN_UNSERVED:&[(&str, &str)] = &[];

/// Channels the vanilla workbench registers on its own process side
/// (`registerChannel`); Mountain never serves them as a server, so the
/// requested-channel gate accepts them as renderer-owned.
pub const RENDERER_CHANNELS:&[(&str, &str)] = &[(
	"extensionRecommendationNotification",
	"renderer registers it on the shared-process service (extension \
		 recommendation notifications)",
)];

/// One server-pushed channel event to publish after the reply.
#[derive(Clone, Debug, PartialEq)]
pub struct Published {
	/// Channel name (vanilla spelling).
	pub Channel:String,

	/// Event name (e.g. `onDidChangeStorage`).
	pub Event:String,

	/// Event payload.
	pub Data:Value,
}

/// Result of one channel call: the JSON reply plus events to publish.
#[derive(Clone, Debug, PartialEq)]
pub struct Reply {
	/// JSON reply returned to the caller.
	pub Value:Value,

	/// Server-pushed events to publish after the reply.
	pub Events:Vec<Published>,
}

impl Reply {
	/// A reply with no events.
	pub fn Plain(Value:Value) -> Self { Self { Value, Events:Vec::new() } }
}

/// Looks up the Mountain prefix for a vanilla channel.
pub fn Prefix(Channel:&str) -> Option<&'static str> {
	CHANNELS
		.binary_search_by(|Row| Row.0.cmp(Channel))
		.ok()
		.map(|Index| CHANNELS[Index].1)
}

/// Whether a vanilla channel is registered.
pub fn Has_Channel(Channel:&str) -> bool { Prefix(Channel).is_some() }

/// Mountain IPC method for a vanilla channel command.
pub fn Method(Channel:&str, Command:&str) -> Option<String> {
	Prefix(Channel).map(|Prefix| format!("{}:{}", Prefix, Command))
}

/// Converts a vanilla `arg` body into `mountain_ipc_invoke` arguments.
fn Arguments_Of(Arg:&Value) -> Vec<Value> {
	match Arg {
		Value::Null => Vec::new(),

		Value::Array(Items) => Items.clone(),

		Other => vec![Other.clone()],
	}
}

/// Dispatches one vanilla channel call to Mountain's handlers.
///
/// # Errors
///
/// Returns `Unknown channel: <channel>` for an unregistered channel, or the
/// storage/handler error text (e.g. `Unhandled IPC command: ...`).
pub async fn Call(
	Transport:&dyn RendererTransport,

	Channel:&str,

	Command:&str,

	Arg:&Value,
) -> Result<Reply, String> {
	if Channel == "storage" {
		let Outcome = StorageChannel::Call(Transport, Command, Arg).await?;

		let Events = match Outcome.Changes.is_empty() {
			true => Vec::new(),

			false => {
				let Changed:Vec<Value> = Outcome
					.Changes
					.iter()
					.filter_map(|(Key, Value)| {
						Value
							.as_ref()
							.map(|Value| serde_json::json!([Key, Value]))
					})
					.collect();

				let Deleted:Vec<String> = Outcome
					.Changes
					.iter()
					.filter_map(|(Key, Value)| {
						Value.is_none().then(|| Key.clone())
					})
					.collect();

				vec![Published {
					Channel:"storage".to_string(),

					Event:"onDidChangeStorage".to_string(),

					Data:serde_json::json!({
						"changed": Changed,
						"deleted": Deleted,
					}),
				}]
			},
		};

		return Ok(Reply { Value:Outcome.Value, Events });
	}

	let IPC_Method = Method(Channel, Command)
		.ok_or_else(|| format!("Unknown channel: {}", Channel))?;

	Ok(Reply::Plain(
		dispatch_renderer_method(
			Transport,
			IPC_Method,
			Value::Array(Arguments_Of(Arg)),
			None,
		)
		.await?,
	))
}
