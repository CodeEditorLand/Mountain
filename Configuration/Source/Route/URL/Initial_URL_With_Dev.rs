//! # LibraryMountain::Route::URL::Initial_URL_With_Dev: explicit webview URL builder

/// Builds the webview URL for `Route` with explicit `RemoteURL` and `DevURL`.
///
/// - `Workbench=Server`: the vanilla server URL (`<ServerURL>/?<Query>` or
///   `<ServerURL>/`).
/// - `Workbench=RemoteWeb`: `<RemoteURL>/?<Query>` when `RemoteURL` is set,
///   else `<ServerURL>/...` when `ServerURL` is set, else the localhost
///   `index.html` fallback.
/// - `Workbench=Embedded`: empty (the caller uses `WebviewURL::App`; see
///   `Embedded_App_Path` for the asset-protocol path including `Query`).
/// - otherwise: `<DevURL>/index.html` (or `<DevURL>/?<Query>`) when `DevURL` is
///   non-empty, else `<LocalhostURL>/index.html` (or
///   `<LocalhostURL>/?<Query>`).
pub fn Fn(
	Route: &RouteRecordRow,

	LocalhostURL: &str,

	ServerURL: &str,

	RemoteURL: &str,

	DevURL: &str,

	Query: &str,
) -> String {
	let With_Query = |Base: &str| {
		if Query.is_empty() {
			format!("{}/", Base.trim_end_matches('/'))
		} else {
			format!("{}/?{}", Base.trim_end_matches('/'), Query)
		}
	};

	let LocalBase =
		if !DevURL.trim().is_empty() { DevURL.trim() } else { LocalhostURL };

	match Route.Workbench {
		Workbench::Enum::DimensionWorkbench::Server => With_Query(ServerURL),

		Workbench::Enum::DimensionWorkbench::RemoteWeb => {
			if !RemoteURL.trim().is_empty() {
				With_Query(RemoteURL.trim())
			} else if !ServerURL.trim().is_empty() {
				With_Query(ServerURL.trim())
			} else if Query.is_empty() {
				format!("{}/index.html", LocalhostURL.trim_end_matches('/'))
			} else {
				format!("{}/?{}", LocalhostURL.trim_end_matches('/'), Query)
			}
		},

		Workbench::Enum::DimensionWorkbench::Embedded => String::new(),

		_ => {
			if Query.is_empty() {
				format!("{}/index.html", LocalBase.trim_end_matches('/'))
			} else {
				format!("{}/?{}", LocalBase.trim_end_matches('/'), Query)
			}
		},
	}
}

/// Returns the `WebviewUrl::App` path for the Embedded workbench.
///
/// A non-empty `Query` becomes a query-only relative reference (`?folder=...`)
/// so Tauri resolves it against the app origin (`/` on Windows,
/// `tauri://localhost/` elsewhere, the dev URL in dev builds) and the asset
/// protocol boots directly into the restored workspace. An empty query keeps
/// the plain `index.html` root.
pub fn Embedded_App_Path(Query: &str) -> String {
	if Query.is_empty() {
		"index.html".to_string()
	} else {
		format!("?{}", Query)
	}
}

#[cfg(test)]
mod Tests {
	#[test]
	fn Embedded_App_Path_Carries_The_Folder_Query() {
		assert_eq!(super::Embedded_App_Path(""), "index.html");

		assert_eq!(
			super::Embedded_App_Path("folder=D%3A%5Cwork"),
			"?folder=D%3A%5Cwork"
		);
	}
}

use crate::Route::{Dimension::Workbench, Record::RouteRecordRow};
