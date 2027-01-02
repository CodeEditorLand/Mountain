//! # LibraryMountain::Route::Resolution::From_Pairs: pure route resolution

/// Resolves a route from `(key, value)` pairs (pure; tests call this directly).
///
/// # Errors
///
/// Returns `Invalid_Route: <Field>=<value>: ...` for an unknown preset,
/// profile or dimension value.
pub fn Fn(Values: &[(&str, &str)]) -> Result<RouteRecordRow, String> {
	let Lookup = |Key: &str| -> Option<&str> {
		Values.iter().find(|Row| Row.0 == Key).map(|Row| Row.1)
	};

	let mut Route = match Lookup(Common::Domain::Route::Environment::Route) {
		Some(Name) => {
			Preset::Fn(Name).ok_or_else(|| {
				format!(
					"Invalid_Route: {}={}: unknown route preset (known: {})",
					Common::Domain::Route::Environment::Route,
					Name,
					Presets::Const::Const
						.iter()
 						.map(|Row| Row.Name)
						.collect::<Vec<_>>()
						.join(", ")
				)
			})?
		},

		None => {
			match Lookup(Common::Domain::Route::Environment::Profile) {
				Some(Profile) => {
					Profile_Route::Fn(Profile).ok_or_else(|| {
						format!(
							"Invalid_Route: {}={}: unknown profile (known: {})",
							Common::Domain::Route::Environment::Profile,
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

	if let Some(Text) = Lookup(Common::Domain::Route::Environment::Shell) {
		Route.Shell = Shell::From_Str::Fn(Text).ok_or_else(|| {
			format!(
				"Invalid_Route: {}={}: unknown shell (allowed: Tauri, Browser, Node, Electron)",

				Common::Domain::Route::Environment::Shell,

				Text
			)
		})?;
	}

	if let Some(Text) = Lookup(Common::Domain::Route::Environment::Workbench) {
		Route.Workbench = Workbench::From_Str::Fn(Text).ok_or_else(|| {
			format!(
				"Invalid_Route: {}={}: unknown workbench (allowed: Server, Static, Bundled, Sky, Embedded, RemoteWeb, Desktop, None)",

				Common::Domain::Route::Environment::Workbench,

				Text
			)
		})?;
	}

	if let Some(Text) =
		Lookup(Common::Domain::Route::Environment::ExtensionHost)
	{
		Route.ExtensionHost = ExtensionHost::From_Str::Fn(Text).ok_or_else(|| {
			format!(
				"Invalid_Route: {}={}: unknown extension host (allowed: ServerNode, CocoonNode, CocoonInProcess, GroveWASM, WebWorker, None)",

				Common::Domain::Route::Environment::ExtensionHost,

				Text
			)
		})?;
	}

	if let Some(Text) = Lookup(Common::Domain::Route::Environment::Transport) {
		Route.Transport = Transport::From_Str::Fn(Text).ok_or_else(|| {
			format!(
				"Invalid_Route: {}={}: unknown transport (allowed: ServerWS, TauriIPC, TauriChannel, TauriEvents, WebSocketDirect, VinegRPC, VinegRPCWeb, ElectronIPC, None)",

				Common::Domain::Route::Environment::Transport,

				Text
			)
		})?;
	}

	if let Some(Text) = Lookup(Common::Domain::Route::Environment::Compile) {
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
	Record::RouteRecordRow,
	Table::Default_Route,
};
