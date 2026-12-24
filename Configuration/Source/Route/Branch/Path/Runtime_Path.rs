//! # LibraryMountain::Route::Branch::Path::Runtime_Path: runtime path name

use crate::Route::Dimension::{ExtensionHost, Shell, Transport, Workbench};
use crate::Route::Record::Struct;

/// The runtime path a build takes for `Route`, named after the variant
/// campaign families:
///
/// - `electron-service` (R7): `Shell=Electron` - no Tauri window; the Electron
///   host owns the renderer and the `ElectronIPC` transport.
/// - `headless-service` (R33, HeadlessWorker): `Shell=Node` or `Workbench=None`
///   - no window; Vine gRPC/Cocoon (when `RouteCocoon`) and Air run as the
///   service.
/// - `server-window` (R2): `Workbench=Server` - `ServerManagement` launches the
///   vanilla Node server and the window loads its URL.
/// - `remote-window` (R12): `Workbench=RemoteWeb` - the window loads
///   `LandRemoteURL` (then server URL, then localhost fallback).
/// - `embedded-window` (R30/R31): `Workbench=Embedded` - the window loads
///   `WebviewUrl::App("index.html")` from the bundled assets.
/// - `worker-window` (R10): `ExtensionHost=WebWorker` - window + localhost
///   shims + channel server, no Cocoon sidecar.
/// - `static-window` (R4): `Workbench=Static`, `ExtensionHost=None` - window +
///   localhost shims + channel server, no extension host.
/// - `ipc-window` (R5): remaining Tauri window routes that serve the R5 channel
///   server (`Uses_Channel_Server`).
/// - `window`: any other window route, including the Vine gRPC transports
///   (`VineGRPC`, `VineGRPCWeb`), which talk gRPC instead of the R5 channel
///   server (`Uses_Channel_Server` is false).
pub fn Fn(Route:&Struct) -> &'static str {
	use crate::Route::Branch::Predicate::{
		Embedded_Branch, Server_Branch, Uses_Channel_Server,
	};

	if Route.Shell == Shell::Enum::Enum::Electron {
		return "electron-service";
	}

	if Route.Shell == Shell::Enum::Enum::Node
		|| Route.Workbench == Workbench::Enum::Enum::None
	{
		return "headless-service";
	}

	if Server_Branch::Fn(Route) {
		return "server-window";
	}

	if Route.Workbench == Workbench::Enum::Enum::RemoteWeb {
		return "remote-window";
	}

	if Embedded_Branch::Fn(Route) {
		return "embedded-window";
	}

	if Route.ExtensionHost == ExtensionHost::Enum::Enum::WebWorker {
		return "worker-window";
	}

	if matches!(
		Route.Transport,
		Transport::Enum::Enum::VineGRPC | Transport::Enum::Enum::VineGRPCWeb
	) {
		return "window";
	}

	if Route.Workbench == Workbench::Enum::Enum::Static
		&& Route.ExtensionHost == ExtensionHost::Enum::Enum::None
		&& Uses_Channel_Server::Fn(Route)
	{
		return "static-window";
	}

	if Uses_Channel_Server::Fn(Route) {
		return "ipc-window";
	}

	"window"
}
