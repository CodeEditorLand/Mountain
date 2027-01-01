//! # LibraryMountain::Route::URL::Initial_URL_With: webview URL with live dev URL

/// Builds the webview URL for `Route` using `LandRemoteURL` for `RemoteWeb`
/// and `LandDevURL` for the static/sky/bundled workbench.
pub fn Fn(
	Route:&RouteRecordRow,

	LocalhostURL:&str,

	ServerURL:&str,

	RemoteURL:&str,

	Query:&str,
) -> String {

	super::Initial_URL_With_Dev::Fn(
		Route,

		LocalhostURL,

		ServerURL,

		RemoteURL,

		&super::Dev_URL::Fn(),

		Query,
	)
}

use crate::Route::Record::RouteRecordRow;
