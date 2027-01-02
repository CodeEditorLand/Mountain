//! # LibraryMountain::Path: the owner-named tree path scheme
//!
//! ## Contract
//!
//! - Delegates every root, builder and extractor to `Common::Surface::Path`;
//!   `Files::SourceFile::Fn(<Surface>)` and `Files::TileID::Fn(<Surface>)` keep
//!   Mountain's public names and return the same strings as before.
//! - `Extract::FromSource::Fn(<File>)` and `Extract::FromTile::Fn(<Tile>) ->
//!   Option<&str>` delegate to `Common::Surface::Path` with `Mountain` as the
//!   Element.
//! - `MUST` keep one spelling of the tree roots and the `Mountain/` tile
//!   prefix; the roots are aliases of the Common constants.
//! - Refuses paths outside the tree, paths without a `.rs` suffix and empty
//!   surfaces with `None` (mechanism: `Common::Surface::Path::From*`);
//!   `FromTile` refuses ids without the `Mountain/` prefix or with an empty
//!   surface.
//!
//! ## Limits
//!
//! - Does not check filesystem existence or validate surface characters.
//! - Does not spell the fixed generated table files under
//!   `Configuration/Generated/Surface` and `Configuration/Generated/Transport`;
//!   Maintain Codegen Protocol, LanguageFeatureSurface and Transport own those
//!   paths.
//!
//! Because: the build script and ProviderLookup must spell the same paths and
//! tile id; Mountain delegates to the single Common owner and keeps these
//! aliases for its existing callers.
//!
//! ## Hierarchy
//!
//! - `Roots`: `Tree` (roots and tile prefix), `File` (table file names).
//! - `Files`: `SourceFile`, `TileID`.
//! - `Extract`: `FromSource`, `FromTile`.

pub mod Extract;

pub mod Files;

pub mod Roots;
