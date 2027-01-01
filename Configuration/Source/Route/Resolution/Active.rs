//! # LibraryMountain::Route::Resolution::Active: the active process route

/// Publishes the route resolved once at boot so runtime branch decisions read
/// the same record as the build-organization route.
pub fn Set(Route: &RouteRecordRow) { let _ = Published.set(Route.clone()); }

/// Returns the published boot route, or resolves it from the environment on
/// each call when no boot route was published (tests and direct library use).
///
/// The fallback never fails: an invalid environment value falls back to the
/// build-time default preset (`LAND_BUILD_ROUTE`, else `Sidecar`), which is
/// always a valid preset.
pub fn Fn() -> RouteRecordRow {
	if let Some(Route) = Published.get() {
		return Route.clone();
	}

	match super::From_Env::Fn() {
		Ok(Route) => Route,

		Err(_) => {
			crate::Route::Lookup::Preset::Fn(
				crate::Route::Table::Default_Route::Const,
			)
			.or_else(|| {
				crate::Route::Lookup::Preset::Fn(
					Common::Domain::Route::Environment::Default,
				)
			})
			.expect("the default route preset is declared")
		},
	}
}

static Published: std::sync::OnceLock<RouteRecordRow> =
	std::sync::OnceLock::new();

use crate::Route::Record::RouteRecordRow;
