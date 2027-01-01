/// Sorted `(vanilla channel, Mountain IPC prefix)` mapping.
pub const Const:[(&str, &str); 79] = [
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

	("github", "github"),

	("githubCredentials", "githubCredentials"),

	("history", "history"),

	("keybinding", "keybinding"),

	("keyboardLayout", "keyboardLayout"),

	("label", "label"),

	("language", "language"),

	("languageDetection", "languageDetection"),

	("languageModelEndpoint", "languageModelEndpoint"),

	("languagePacks", "languagePacks"),

	("languages", "languages"),

	("launch", "launch"),

	("lifecycle", "lifecycle"),

	("localFilesystem", "file"),

	("localPty", "localPty"),

	("localTranscription", "localTranscription"),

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

use serde_json::Value;

use crate::{
	IPC::ChannelServer::StorageChannel,
	Transport::RendererAdapter::{
		Contract::RendererTransport::ContractRendererTransport as RendererTransport,
		Operations::DispatchRendererMethod,
	},
};
