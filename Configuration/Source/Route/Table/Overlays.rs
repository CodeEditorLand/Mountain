//! # LibraryMountain::Route::Table::Overlays: overlay names and implied routes

/// Existing `.env.Land.*` overlays: route implication (`Some` preset) or
/// `None` when the overlay only tunes tiers/runtime and leaves the route alone.
///
/// Mirror of the Water-generated `Kind: "Overlay"` rows in
/// `Generated::Index::Route::ROUTES` (`Route: "Unchanged"` means `None`); kept
/// as a literal tuple table for Maintain's source parser and the
/// `--no-default-features` fallback. `Test/RouteGenerated.rs` proves it equals
/// the generated rows.
pub const Const:[(&str, Option<&str>); 13] = [
	("Bundled", Some("Bundled")),

	("Diagnostics", None),

	("Extensions", None),

	("Full", None),

	("Node", None),

	("NodeFirst", None),

	("PostHog", None),

	("Production", None),

	("Production.Node", None),

	("Production.Shim", None),

	("RustOnly", None),

	("Shim", None),

	("Telemetry", None),
];
