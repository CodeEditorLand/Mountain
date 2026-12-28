//! # LibraryMountain::Route::Table::Presets: named route presets

/// Named route presets, sorted by name.
///
/// Re-exported from the one authored owner,
/// `Common::Domain::Route::Presets::Const`; Mountain no longer keeps a
/// parallel literal table. Water's
/// `Policy::Surface::RouteRecord::Constants::Presets` and Maintain's
/// `Build::Resolution::Route::Parse` read the same Common rows, and
/// `Test/RouteGenerated.rs` pins each preset's dimensions against Water's
/// generated rows.
pub use Common::Domain::Route::Presets::Const;
