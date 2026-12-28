//! # LibraryMountain::Route::Table::Overlays: overlay names and implied routes

/// Existing `.env.Land.*` overlays: route implication (`Some` preset) or
/// `None` when the overlay only tunes tiers/runtime and leaves the route
/// alone.
///
/// Re-exported from the one authored owner,
/// `Common::Domain::Route::Overlays::Const`; Mountain no longer keeps a
/// parallel literal table. Water's
/// `Policy::Surface::RouteRecord::Constants::Overlays` and Maintain's
/// `Build::Resolution::Route::Parse` read the same Common rows, and
/// `Test/RouteGenerated.rs` proves they equal the generated
/// `Kind: "Overlay"` rows in `Generated::Index::Route::ROUTES`.
pub use Common::Domain::Route::Overlays::Const;
