//! # LibraryMountain::Route::Resolution::Validate: Route-Matrix invariants

/// Checks the Route-Matrix invariants; an invalid combination names the field.
///
/// # Errors
///
/// Returns `Invalid_Route: <Field>=<value>: <reason>` for the first violation.
pub fn Fn(Route:&Struct) -> Result<(), String> {

	let Shell_Text = Shell::As_Str::Fn(Route.Shell);

	let Workbench_Text = Workbench::As_Str::Fn(Route.Workbench);

	let ExtensionHost_Text = ExtensionHost::As_Str::Fn(Route.ExtensionHost);

	let Transport_Text = Transport::As_Str::Fn(Route.Transport);

	let Compile_Text = Route.Compile.join(",");

	let Has = |Flavour:&str| Route.Compile.iter().any(|Item| Item == Flavour);

	if Route.Compile.is_empty() {
		return Err(format!(
			"Invalid_Route: Compile={}: must name at least one compile flavour",

			Compile_Text
		));
	}

	if Route.Workbench == Workbench::Enum::Enum::Server {
		if Route.ExtensionHost != ExtensionHost::Enum::Enum::ServerNode {
			return Err(format!(
				"Invalid_Route: ExtensionHost={}: Workbench=Server requires ExtensionHost=ServerNode",

				ExtensionHost_Text
			));
		}

		if Route.Transport != Transport::Enum::Enum::ServerWS {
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

			Shell::Enum::Enum::Tauri
				| Shell::Enum::Enum::Browser
				| Shell::Enum::Enum::Node
		) {
			return Err(format!(
				"Invalid_Route: Shell={}: Workbench=Server requires Shell=Tauri, Browser or Node",

				Shell_Text
			));
		}
	}

	if Route.Workbench == Workbench::Enum::Enum::Desktop {
		if Route.Shell != Shell::Enum::Enum::Electron {
			return Err(format!(
				"Invalid_Route: Shell={}: Workbench=Desktop requires Shell=Electron",

				Shell_Text
			));
		}

		if Route.Transport != Transport::Enum::Enum::ElectronIPC {
			return Err(format!(
				"Invalid_Route: Transport={}: Workbench=Desktop requires Transport=ElectronIPC",

				Transport_Text
			));
		}

		if !matches!(
			Route.ExtensionHost,

			ExtensionHost::Enum::Enum::ServerNode
				| ExtensionHost::Enum::Enum::CocoonNode
				| ExtensionHost::Enum::Enum::None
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

	if Route.Workbench == Workbench::Enum::Enum::RemoteWeb {
		if Route.Shell == Shell::Enum::Enum::Electron {
			return Err(format!(
				"Invalid_Route: Shell={}: Workbench=RemoteWeb cannot use Shell=Electron",

				Shell_Text
			));
		}

		if !matches!(
			Route.ExtensionHost,

			ExtensionHost::Enum::Enum::ServerNode
				| ExtensionHost::Enum::Enum::None
		) {
			return Err(format!(
				"Invalid_Route: ExtensionHost={}: Workbench=RemoteWeb requires ExtensionHost=ServerNode or None",

				ExtensionHost_Text
			));
		}

		if Route.Transport != Transport::Enum::Enum::ServerWS {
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

	if Route.Workbench == Workbench::Enum::Enum::None {
		if Route.Shell != Shell::Enum::Enum::Node {
			return Err(format!(
				"Invalid_Route: Shell={}: Workbench=None requires Shell=Node (headless)",

				Shell_Text
			));
		}

		if Route.ExtensionHost == ExtensionHost::Enum::Enum::ServerNode {
			return Err(format!(
				"Invalid_Route: ExtensionHost={}: Workbench=None requires ExtensionHost=CocoonNode, WebWorker, GroveWASM or None",

				ExtensionHost_Text
			));
		}

		if !matches!(
			Route.Transport,

			Transport::Enum::Enum::WebSocketDirect
				| Transport::Enum::Enum::None
		) {
			return Err(format!(
				"Invalid_Route: Transport={}: Workbench=None requires Transport=WebSocketDirect or None",

				Transport_Text
			));
		}
	}

	if matches!(
		Route.Workbench,

		Workbench::Enum::Enum::Static
			| Workbench::Enum::Enum::Bundled
			| Workbench::Enum::Enum::Sky
			| Workbench::Enum::Enum::Embedded
	) {
		if Route.Shell == Shell::Enum::Enum::Electron {
			return Err(format!(
				"Invalid_Route: Shell={}: Workbench={} cannot use Shell=Electron",

				Shell_Text, Workbench_Text
			));
		}

		if Route.ExtensionHost == ExtensionHost::Enum::Enum::ServerNode {
			return Err(format!(
				"Invalid_Route: ExtensionHost={}: Workbench={} cannot use ExtensionHost=ServerNode",

				ExtensionHost_Text, Workbench_Text
			));
		}

		if Route.Shell == Shell::Enum::Enum::Tauri
			&& !super::Tauri_Transport::Fn(Route.Transport)

			&& Route.Transport != Transport::Enum::Enum::VineGRPCWeb
		{
			return Err(format!(
				"Invalid_Route: Transport={}: Shell=Tauri requires Transport=TauriIPC, TauriChannel, TauriEvents, VineGRPC or VineGRPCWeb",

				Transport_Text
			));
		}

		if Route.Shell == Shell::Enum::Enum::Browser
			&& !matches!(
				Route.Transport,

				Transport::Enum::Enum::WebSocketDirect
					| Transport::Enum::Enum::VineGRPCWeb
					| Transport::Enum::Enum::None
			) {
			return Err(format!(
				"Invalid_Route: Transport={}: Shell=Browser requires Transport=WebSocketDirect, VineGRPCWeb or None",

				Transport_Text
			));
		}

		if Route.Shell == Shell::Enum::Enum::Node
			&& !matches!(
				Route.Transport,

				Transport::Enum::Enum::WebSocketDirect
					| Transport::Enum::Enum::None
			) {
			return Err(format!(
				"Invalid_Route: Transport={}: Shell=Node requires Transport=WebSocketDirect or None",

				Transport_Text
			));
		}

		if matches!(
			Route.Workbench,

			Workbench::Enum::Enum::Static
				| Workbench::Enum::Enum::Bundled
				| Workbench::Enum::Enum::Sky
		) && matches!(
			Route.Shell,

			Shell::Enum::Enum::Browser | Shell::Enum::Enum::Node
		) && Route.ExtensionHost == ExtensionHost::Enum::Enum::CocoonNode
			&& Route.Transport == Transport::Enum::Enum::None
		{
			return Err(
				"Invalid_Route: Transport=None: ExtensionHost=CocoonNode requires Transport=WebSocketDirect"
					.into(),
			);
		}

		if Route.Transport == Transport::Enum::Enum::TauriEvents
			&& Route.Workbench != Workbench::Enum::Enum::Sky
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
			ExtensionHost::Enum::Enum::CocoonNode
			| ExtensionHost::Enum::Enum::CocoonInProcess
			| ExtensionHost::Enum::Enum::GroveWASM => {
				if !(Has("ExtensionHost") || Has("IPC")) {
					return Err(format!(
						"Invalid_Route: Compile={}: ExtensionHost={} requires Compile=ExtensionHost or IPC",

						Compile_Text, ExtensionHost_Text
					));
				}
			},

			ExtensionHost::Enum::Enum::WebWorker => {
				if !Has("ExtensionHostWorker") {
					return Err(format!(
						"Invalid_Route: Compile={}: ExtensionHost=WebWorker requires Compile=ExtensionHostWorker",

						Compile_Text
					));
				}
			},

			ExtensionHost::Enum::Enum::None => {
				if Has("ExtensionHost") || Has("ExtensionHostWorker") {
					return Err(format!(
						"Invalid_Route: Compile={}: ExtensionHost=None cannot compile ExtensionHost or ExtensionHostWorker",

						Compile_Text
					));
				}
			},

			ExtensionHost::Enum::Enum::ServerNode => {},
		}
	}

	if Route.Transport == Transport::Enum::Enum::ServerWS
		&& !matches!(
			Route.Workbench,

			Workbench::Enum::Enum::Server | Workbench::Enum::Enum::RemoteWeb
		) {
		return Err(format!(
			"Invalid_Route: Transport=ServerWS: requires Workbench=Server or RemoteWeb (got Workbench={})",

			Workbench_Text
		));
	}

	if super::Tauri_Transport::Fn(Route.Transport)

		&& Route.Shell != Shell::Enum::Enum::Tauri
	{
		return Err(format!(
			"Invalid_Route: Transport={}: requires Shell=Tauri (got Shell={})",

			Transport_Text, Shell_Text
		));
	}

	if Route.Transport == Transport::Enum::Enum::VineGRPCWeb
		&& !matches!(
			Route.Shell,

			Shell::Enum::Enum::Tauri | Shell::Enum::Enum::Browser
		) {
		return Err(format!(
			"Invalid_Route: Transport={}: requires Shell=Tauri or Browser (got Shell={})",

			Transport_Text, Shell_Text
		));
	}

	if Route.Transport == Transport::Enum::Enum::ElectronIPC
		&& Route.Shell != Shell::Enum::Enum::Electron
	{
		return Err(format!(
			"Invalid_Route: Transport=ElectronIPC: requires Shell=Electron (got Shell={})",

			Shell_Text
		));
	}

	if Route.Workbench == Workbench::Enum::Enum::None
		&& Route.Shell != Shell::Enum::Enum::Node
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
	Record::Struct,
};
