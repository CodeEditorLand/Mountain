//! # LibraryMountain::Route::Branch::Path::Runtime_Path: runtime path name

/// The runtime path a build takes for `Route`, named after the variant
/// campaign families:
///
/// - `electron-service` (R7): `Shell=Electron` - no Tauri window; the Electron
///   host owns the renderer and the `ElectronIPC` transport.
/// - `headless-service` (R33, HeadlessWorker): `Workbench=None` or a
///   `Shell=Node` route without the Server workbench - no window; Vine
///   gRPC/Cocoon (when `RouteCocoon`) and Air run as the service.
/// - `server-window` (R1/R2/R29, ServerNode): `Workbench=Server` -
///   `ServerManagement` launches the vanilla Node server (the Tauri window
///   loads its URL; the Node shell and external-browser routes run the server
///   without a window) and the stock extension host serves the workbench.
/// - `remote-window` (R12): `Workbench=RemoteWeb` - the window loads
///   `LandRemoteURL` (then server URL, then localhost fallback).
/// - `embedded-window` (R30/R31): `Workbench=Embedded` - the window loads
///   `WebviewURL::App("index.html")` from the bundled assets.
/// - `worker-window` (R10): `ExtensionHost=WebWorker` - window + localhost
///   shims + channel server, no Cocoon sidecar.
/// - `static-window` (R4): `Workbench=Static`, `ExtensionHost=None` - window +
///   localhost shims + channel server, no extension host.
/// - `ipc-window` (R5): remaining Tauri window routes that serve the R5 channel
///   server (`Uses_Channel_Server`).
/// - `window`: any other window route, including the Vine gRPC transports
///   (`VinegRPC`, `VinegRPCWeb`), which talk gRPC instead of the R5 channel
///   server (`Uses_Channel_Server` is false).
pub fn Fn(Route: &RouteRecordRow) -> &'static str {
	if Route.Shell == Shell::Enum::DimensionShell::Electron {
		return "electron-service";
	}

	if Server_Branch::Fn(Route) {
		return "server-window";
	}

	if Route.Shell == Shell::Enum::DimensionShell::Node
		|| Route.Workbench == Workbench::Enum::DimensionWorkbench::None
	{
		return "headless-service";
	}

	if Route.Workbench == Workbench::Enum::DimensionWorkbench::RemoteWeb {
		return "remote-window";
	}

	if Embedded_Branch::Fn(Route) {
		return "embedded-window";
	}

	if Route.ExtensionHost
		== ExtensionHost::Enum::DimensionExtensionHost::WebWorker
	{
		return "worker-window";
	}

	if matches!(
		Route.Transport,
		Transport::Enum::DimensionTransportEnum::VinegRPC
			| Transport::Enum::DimensionTransportEnum::VinegRPCWeb
	) {
		return "window";
	}

	if Route.Workbench == Workbench::Enum::DimensionWorkbench::Static
		&& Route.ExtensionHost
			== ExtensionHost::Enum::DimensionExtensionHost::None
		&& Uses_Channel_Server::Fn(Route)
	{
		return "static-window";
	}

	if Uses_Channel_Server::Fn(Route) {
		return "ipc-window";
	}

	use crate::Route::Branch::Predicate::{
		Embedded_Branch,
		Server_Branch,
		Uses_Channel_Server,
	};

	"window"
}

use crate::Route::{
	Dimension::{ExtensionHost, Shell, Transport, Workbench},
	Record::RouteRecordRow,
};
