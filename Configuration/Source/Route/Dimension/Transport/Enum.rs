//! # LibraryMountain::Route::Dimension::Transport::Enum: transport values

/// Transport values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {

	/// Vanilla `IMainProcessService`/`ChannelClient` over WebSocket.
	ServerWS,

	/// Tauri IPC + `MainContext` bridge (current Sky/Wind path).
	TauriIPC,

	/// Vanilla `IMainProcessService`/`ChannelClient` over Tauri IPC
	/// framing.
	TauriChannel,

	/// Legacy `sky://` event bridge only.
	TauriEvents,

	/// Standalone Cocoon over WebSocket (Mist direct path).
	WebSocketDirect,

	/// Vine gRPC renderer transport over the Tauri IPC proxy.
	VinegRPC,

	/// Vine gRPC-web renderer transport (Tauri webview or browser tab).
	VinegRPCWeb,

	/// Legacy Electron IPC.
	ElectronIPC,

	/// No renderer transport (headless / no ext host).
	None,
}
