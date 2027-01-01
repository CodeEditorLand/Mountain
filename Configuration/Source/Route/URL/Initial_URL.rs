//! # LibraryMountain::Route::URL::Initial_URL: webview URL for a route

/// Builds the webview URL for `Route` using `LandRemoteURL` for `RemoteWeb`.
///
/// When `LandDevURL` (`Dev_URL()`) is non-empty, returns that dev URL directly
/// before delegating: `<dev>/` for an empty `Query`, `<dev>/?<Query>` for a
/// non-empty `Query` (trailing slash trimmed from `<dev>`).
pub fn Fn(
	Route:&RouteRecordRow,

	LocalhostURL:&str,

	ServerURL:&str,

	Query:&str,
) -> String {

	let Dev = super::Dev_URL::Fn();

	if !Dev.is_empty() {
		let Base = Dev.trim_end_matches('/');

		return if Query.is_empty() {
			format!("{}/", Base)
		} else {
			format!("{}/?{}", Base, Query)
		};
	}

	super::Initial_URL_With::Fn(
		Route,

		LocalhostURL,

		ServerURL,

		&super::Remote_URL::Fn(),

		Query,
	)
}

use crate::Route::Record::RouteRecordRow;
