//! # LibraryMountain::Route::Table::Profiles: build profiles mapped onto presets

/// Every existing build profile mapped onto a preset (never discarded).
///
/// Re-exported from the one authored owner,
/// `Common::Domain::Route::Profiles::Const`; Mountain no longer keeps a
/// parallel literal table. Water's
/// `Policy::Surface::RouteRecord::Constants::Profiles` and Maintain's
/// `Build::Resolution::Route::Parse` read the same Common rows, and
/// `Test/RouteGenerated.rs` proves they equal the generated
/// `Kind: "Profile"` rows in `Generated::Index::Route::ROUTES`.
pub use Common::Domain::Route::Profiles::Const;
