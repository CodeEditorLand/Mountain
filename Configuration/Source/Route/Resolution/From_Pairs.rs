//! # LibraryMountain::Route::Resolution::From_Pairs: pure route resolution

/// Resolves a route from `(key, value)` pairs (pure; tests call this directly).
///
/// # Errors
///
/// Returns `Invalid_Route: <Field>=<value>: ...` for an unknown preset,
/// profile or dimension value.
pub fn Fn(Values:&[(&str, &str)]) -> Result<Struct, String> {
	let Lookup = |Key:&str| -> Option<&str> {
		Values.iter().find(|Row| Row.0 == Key).map(|Row| Row.1)
	};

	let mut Route = match Lookup("LandRoute") {
		Some(Name) => {
			Preset::Fn(Name).ok_or_else(|| {
				format!(
					"Invalid_Route: LandRoute={}: unknown route preset (known: {})",
					Name,
					Presets::Const
						.iter()
						.map(|Row| Row.0)
						.collect::<Vec<_>>()
						.join(", ")
				)
			})?
		},

		None => {
			match Lookup("LandProfile") {
				Some(Profile) => {
					Profile_Route::Fn(Profile).ok_or_else(|| {
						format!(
							"Invalid_Route: LandProfile={}: unknown profile (known: {})",
							Profile,
							Profiles::Const
								.iter()
								.map(|Row| Row.0)
								.collect::<Vec<_>>()
								.join(", ")
						)
					})?
				},

				None => {
					Preset::Fn(Default_Route::Const).ok_or_else(|| {
						format!(
							"Invalid_Route: default preset {} is unknown",
							Default_Route::Const
						)
					})?
				},
			}
		},
	};

	if let Some(Text) = Lookup("LandShell") {
		Route.Shell = Shell::From_Str::Fn(Text).ok_or_else(|| {
			format!(
				"Invalid_Route: LandShell={}: unknown shell (allowed: Tauri, Browser, Node, Electron)",

				Text
			)
		})?;
	}

	if let Some(Text) = Lookup("LandWorkbench") {
		Route.Workbench = Workbench::From_Str::Fn(Text).ok_or_else(|| {
			format!(
				"Invalid_Route: LandWorkbench={}: unknown workbench (allowed: Server, Static, Bundled, Sky, Embedded, RemoteWeb, Desktop, None)",

				Text
			)
		})?;
	}

	if let Some(Text) = Lookup("LandExtensionHost") {
		Route.ExtensionHost = ExtensionHost::From_Str::Fn(Text).ok_or_else(|| {
			format!(
				"Invalid_Route: LandExtensionHost={}: unknown extension host (allowed: ServerNode, CocoonNode, CocoonInProcess, GroveWASM, WebWorker, None)",

				Text
			)
		})?;
	}

	if let Some(Text) = Lookup("LandTransport") {
		Route.Transport = Transport::From_Str::Fn(Text).ok_or_else(|| {
			format!(
				"Invalid_Route: LandTransport={}: unknown transport (allowed: ServerWS, TauriIPC, TauriChannel, TauriEvents, WebSocketDirect, VinegRPC, VinegRPCWeb, ElectronIPC, None)",

				Text
			)
		})?;
	}

	if let Some(Text) = Lookup("LandCompile") {
		Route.Compile = Text
			.split(',')
			.map(str::trim)
			.filter(|Item| !Item.is_empty())
			.map(str::to_string)
			.collect();
	}

	Ok(Route)
}

use Common::Domain::Route::{Presets, Profiles};

use crate::Route::{
	Dimension::{ExtensionHost, Shell, Transport, Workbench},
	Lookup::{Preset, Profile_Route},
	Record::Struct,
	Table::Default_Route,
};
