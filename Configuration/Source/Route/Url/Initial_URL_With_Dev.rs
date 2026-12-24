//! # LibraryMountain::Route::Url::Initial_URL_With_Dev: explicit webview URL builder

use crate::Route::Dimension::Workbench;
use crate::Route::Record::Struct;

/// Builds the webview URL for `Route` with explicit `RemoteURL` and `DevURL`.
///
/// - `Workbench=Server`: the vanilla server URL (`<ServerURL>/?<Query>` or
///   `<ServerURL>/`).
/// - `Workbench=RemoteWeb`: `<RemoteURL>/?<Query>` when `RemoteURL` is set,
///   else `<ServerURL>/...` when `ServerURL` is set, else the localhost
///   `index.html` fallback.
/// - `Workbench=Embedded`: empty (the caller uses `WebviewUrl::App`).
/// - otherwise: `<DevURL>/index.html` (or `<DevURL>/?<Query>`) when `DevURL` is
///   non-empty, else `<LocalhostURL>/index.html` (or
///   `<LocalhostURL>/?<Query>`).
pub fn Fn(
	Route:&Struct,

	LocalhostURL:&str,

	ServerURL:&str,

	RemoteURL:&str,

	DevURL:&str,

	Query:&str,
) -> String {
	let With_Query = |Base:&str| {
		if Query.is_empty() {
			format!("{}/", Base.trim_end_matches('/'))
		} else {
			format!("{}/?{}", Base.trim_end_matches('/'), Query)
		}
	};

	let LocalBase =
		if !DevURL.trim().is_empty() { DevURL.trim() } else { LocalhostURL };

	match Route.Workbench {
		Workbench::Enum::Enum::Server => With_Query(ServerURL),

		Workbench::Enum::Enum::RemoteWeb => {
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

		Workbench::Enum::Enum::Embedded => String::new(),

		_ => {
			if Query.is_empty() {
				format!("{}/index.html", LocalBase.trim_end_matches('/'))
			} else {
				format!("{}/?{}", LocalBase.trim_end_matches('/'), Query)
			}
		},
	}
}
