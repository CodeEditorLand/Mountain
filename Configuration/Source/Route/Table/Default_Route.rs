//! # LibraryMountain::Route::Table::Default_Route: the build-time default preset

/// Default route when no `LandRoute`/`LandProfile` is set: the preset the
/// build was configured for (`LandPreset` at build time, emitted as
/// `LAND_BUILD_ROUTE` by the build script), else `Sidecar`.
pub const Const: &str = env!("LAND_BUILD_ROUTE");
