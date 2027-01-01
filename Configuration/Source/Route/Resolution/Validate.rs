//! # LibraryMountain::Route::Resolution::Validate: Route-Matrix invariants

/// Checks the Route-Matrix invariants; an invalid combination names the field.
///
/// # Errors
///
/// Returns `Invalid_Route: <Field>=<value>: <reason>` for the first violation.
pub fn Fn(Route: &RouteRecordRow) -> Result<(), String> {
	let Shell_Text = Shell::As_Str::Fn(Route.Shell);

	let Workbench_Text = Workbench::As_Str::Fn(Route.Workbench);

	let ExtensionHost_Text = ExtensionHost::As_Str::Fn(Route.ExtensionHost);

	let Transport_Text = Transport::As_Str::Fn(Route.Transport);

	let Compile_Text = Route.Compile.join(",");

	let Has = |Flavour: &str| Route.Compile.iter().any(|Item| Item == Flavour);

	if Route.Compile.is_empty() {
		return Err(format!(
			"Invalid_Route: Compile={}: must name at least one compile flavour",
			Compile_Text
		));
	}

	if Route.Workbench == Workbench::Enum::DimensionWorkbench::Server {
		if Route.ExtensionHost
			!= ExtensionHost::Enum::DimensionExtensionHost::ServerNode
		{
			return Err(format!(
				"Invalid_Route: ExtensionHost={}: Workbench=Server requires ExtensionHost=ServerNode",
				ExtensionHost_Text
			));
		}

		if Route.Transport != Transport::Enum::DimensionTransportEnum::ServerWS
		{
			return Err(format!(
				"Invalid_Route: Transport={}: Workbench=Server requires Transport=ServerWS",
				Transport_Text
			));
		}

		if !Has("Server") || Has("Static") || Has("IPC") || Has("ExtensionHost")
		{
			return Err(format!(
				"Invalid_Route: Compile={}: Workbench=Server requires Compile=Server",
				Compile_Text
			));
		}

		if !matches!(
			Route.Shell,
			Shell::Enum::DimensionShell::Tauri
				| Shell::Enum::DimensionShell::Browser
				| Shell::Enum::DimensionShell::Node
		) {
			return Err(format!(
				"Invalid_Route: Shell={}: Workbench=Server requires Shell=Tauri, Browser or Node",
				Shell_Text
			));
		}
	}

	if Route.Workbench == Workbench::Enum::DimensionWorkbench::Desktop {
		if Route.Shell != Shell::Enum::DimensionShell::Electron {
			return Err(format!(
				"Invalid_Route: Shell={}: Workbench=Desktop requires Shell=Electron",
				Shell_Text
			));
		}

		if Route.Transport
			!= Transport::Enum::DimensionTransportEnum::ElectronIPC
		{
			return Err(format!(
				"Invalid_Route: Transport={}: Workbench=Desktop requires Transport=ElectronIPC",
				Transport_Text
			));
		}

		if !matches!(
			Route.ExtensionHost,
			ExtensionHost::Enum::DimensionExtensionHost::ServerNode
				| ExtensionHost::Enum::DimensionExtensionHost::CocoonNode
				| ExtensionHost::Enum::DimensionExtensionHost::None
		) {
			return Err(format!(
				"Invalid_Route: ExtensionHost={}: Workbench=Desktop requires ExtensionHost=ServerNode, CocoonNode or None",
				ExtensionHost_Text
			));
		}

		if !Has("Desktop") {
			return Err(format!(
				"Invalid_Route: Compile={}: Workbench=Desktop requires Compile=Desktop",
				Compile_Text
			));
		}
	}

	if Route.Workbench == Workbench::Enum::DimensionWorkbench::RemoteWeb {
		if Route.Shell == Shell::Enum::DimensionShell::Electron {
			return Err(format!(
				"Invalid_Route: Shell={}: Workbench=RemoteWeb cannot use Shell=Electron",
				Shell_Text
			));
		}

		if !matches!(
			Route.ExtensionHost,
			ExtensionHost::Enum::DimensionExtensionHost::ServerNode
				| ExtensionHost::Enum::DimensionExtensionHost::None
		) {
			return Err(format!(
				"Invalid_Route: ExtensionHost={}: Workbench=RemoteWeb requires ExtensionHost=ServerNode or None",
				ExtensionHost_Text
			));
		}

		if Route.Transport != Transport::Enum::DimensionTransportEnum::ServerWS
		{
			return Err(format!(
				"Invalid_Route: Transport={}: Workbench=RemoteWeb requires Transport=ServerWS",
				Transport_Text
			));
		}

		if !Has("Static") {
			return Err(format!(
				"Invalid_Route: Compile={}: Workbench=RemoteWeb requires Compile=Static",
				Compile_Text
			));
		}
	}

	if Route.Workbench == Workbench::Enum::DimensionWorkbench::None {
		if Route.Shell != Shell::Enum::DimensionShell::Node {
			return Err(format!(
				"Invalid_Route: Shell={}: Workbench=None requires Shell=Node (headless)",
				Shell_Text
			));
		}

		if Route.ExtensionHost
			== ExtensionHost::Enum::DimensionExtensionHost::ServerNode
		{
			return Err(format!(
				"Invalid_Route: ExtensionHost={}: Workbench=None requires ExtensionHost=CocoonNode, WebWorker, GroveWASM or None",
				ExtensionHost_Text
			));
		}

		if !matches!(
			Route.Transport,
			Transport::Enum::DimensionTransportEnum::WebSocketDirect
				| Transport::Enum::DimensionTransportEnum::None
		) {
			return Err(format!(
				"Invalid_Route: Transport={}: Workbench=None requires Transport=WebSocketDirect or None",
				Transport_Text
			));
		}
	}

	if matches!(
		Route.Workbench,
		Workbench::Enum::DimensionWorkbench::Static
			| Workbench::Enum::DimensionWorkbench::Bundled
			| Workbench::Enum::DimensionWorkbench::Sky
			| Workbench::Enum::DimensionWorkbench::Embedded
	) {
		if Route.Shell == Shell::Enum::DimensionShell::Electron {
			return Err(format!(
				"Invalid_Route: Shell={}: Workbench={} cannot use Shell=Electron",
				Shell_Text, Workbench_Text
			));
		}

		if Route.ExtensionHost
			== ExtensionHost::Enum::DimensionExtensionHost::ServerNode
		{
			return Err(format!(
				"Invalid_Route: ExtensionHost={}: Workbench={} cannot use ExtensionHost=ServerNode",
				ExtensionHost_Text, Workbench_Text
			));
		}

		if Route.Shell == Shell::Enum::DimensionShell::Tauri
			&& !super::Tauri_Transport::Fn(Route.Transport)
			&& Route.Transport
				!= Transport::Enum::DimensionTransportEnum::VinegRPCWeb
		{
			return Err(format!(
				"Invalid_Route: Transport={}: Shell=Tauri requires Transport=TauriIPC, TauriChannel, TauriEvents, VinegRPC or VinegRPCWeb",
				Transport_Text
			));
		}

		if Route.Shell == Shell::Enum::DimensionShell::Browser
			&& !matches!(
				Route.Transport,
				Transport::Enum::DimensionTransportEnum::WebSocketDirect
					| Transport::Enum::DimensionTransportEnum::VinegRPCWeb
					| Transport::Enum::DimensionTransportEnum::None
			) {
			return Err(format!(
				"Invalid_Route: Transport={}: Shell=Browser requires Transport=WebSocketDirect, VinegRPCWeb or None",
				Transport_Text
			));
		}

		if Route.Shell == Shell::Enum::DimensionShell::Node
			&& !matches!(
				Route.Transport,
				Transport::Enum::DimensionTransportEnum::WebSocketDirect
					| Transport::Enum::DimensionTransportEnum::None
			) {
			return Err(format!(
				"Invalid_Route: Transport={}: Shell=Node requires Transport=WebSocketDirect or None",
				Transport_Text
			));
		}

		if matches!(
			Route.Workbench,
			Workbench::Enum::DimensionWorkbench::Static
				| Workbench::Enum::DimensionWorkbench::Bundled
				| Workbench::Enum::DimensionWorkbench::Sky
		) && matches!(
			Route.Shell,
			Shell::Enum::DimensionShell::Browser
				| Shell::Enum::DimensionShell::Node
		) && Route.ExtensionHost
			== ExtensionHost::Enum::DimensionExtensionHost::CocoonNode
			&& Route.Transport == Transport::Enum::DimensionTransportEnum::None
		{
			return Err(
				"Invalid_Route: Transport=None: ExtensionHost=CocoonNode requires Transport=WebSocketDirect"
					.into(),
			);
		}

		if Route.Transport
			== Transport::Enum::DimensionTransportEnum::TauriEvents
			&& Route.Workbench != Workbench::Enum::DimensionWorkbench::Sky
		{
			return Err(format!(
				"Invalid_Route: Transport=TauriEvents: legacy TauriEvents requires Workbench=Sky (got Workbench={})",
				Workbench_Text
			));
		}

		if !(Has("Static") || Has("IPC")) {
			return Err(format!(
				"Invalid_Route: Compile={}: Workbench={} requires Compile=Static or IPC",
				Compile_Text, Workbench_Text
			));
		}

		match Route.ExtensionHost {
			ExtensionHost::Enum::DimensionExtensionHost::CocoonNode
			| ExtensionHost::Enum::DimensionExtensionHost::CocoonInProcess
			| ExtensionHost::Enum::DimensionExtensionHost::GroveWASM => {
				if !(Has("ExtensionHost") || Has("IPC")) {
					return Err(format!(
						"Invalid_Route: Compile={}: ExtensionHost={} requires Compile=ExtensionHost or IPC",
						Compile_Text, ExtensionHost_Text
					));
				}
			},

			ExtensionHost::Enum::DimensionExtensionHost::WebWorker => {
				if !Has("ExtensionHostWorker") {
					return Err(format!(
						"Invalid_Route: Compile={}: ExtensionHost=WebWorker requires Compile=ExtensionHostWorker",
						Compile_Text
					));
				}
			},

			ExtensionHost::Enum::DimensionExtensionHost::None => {
				if Has("ExtensionHost") || Has("ExtensionHostWorker") {
					return Err(format!(
						"Invalid_Route: Compile={}: ExtensionHost=None cannot compile ExtensionHost or ExtensionHostWorker",
						Compile_Text
					));
				}
			},

			ExtensionHost::Enum::DimensionExtensionHost::ServerNode => {},
		}
	}

	if Route.Transport == Transport::Enum::DimensionTransportEnum::ServerWS
		&& !matches!(
			Route.Workbench,
			Workbench::Enum::DimensionWorkbench::Server
				| Workbench::Enum::DimensionWorkbench::RemoteWeb
		) {
		return Err(format!(
			"Invalid_Route: Transport=ServerWS: requires Workbench=Server or RemoteWeb (got Workbench={})",
			Workbench_Text
		));
	}

	if super::Tauri_Transport::Fn(Route.Transport)
		&& Route.Shell != Shell::Enum::DimensionShell::Tauri
	{
		return Err(format!(
			"Invalid_Route: Transport={}: requires Shell=Tauri (got Shell={})",
			Transport_Text, Shell_Text
		));
	}

	if Route.Transport == Transport::Enum::DimensionTransportEnum::VinegRPCWeb
		&& !matches!(
			Route.Shell,
			Shell::Enum::DimensionShell::Tauri
				| Shell::Enum::DimensionShell::Browser
		) {
		return Err(format!(
			"Invalid_Route: Transport={}: requires Shell=Tauri or Browser (got Shell={})",
			Transport_Text, Shell_Text
		));
	}

	if Route.Transport == Transport::Enum::DimensionTransportEnum::ElectronIPC
		&& Route.Shell != Shell::Enum::DimensionShell::Electron
	{
		return Err(format!(
			"Invalid_Route: Transport=ElectronIPC: requires Shell=Electron (got Shell={})",
			Shell_Text
		));
	}

	if Route.Workbench == Workbench::Enum::DimensionWorkbench::None
		&& Route.Shell != Shell::Enum::DimensionShell::Node
	{
		return Err(format!(
			"Invalid_Route: Shell={}: Workbench=None requires Shell=Node",
			Shell_Text
		));
	}

	Ok(())
}

use crate::Route::{
	Dimension::{ExtensionHost, Shell, Transport, Workbench},
	Record::RouteRecordRow,
};
