//! # LibraryMountain::Path: the owner-named tree path scheme
//!
//! ## Contract
//!
//! - Delegates every root, builder and extractor to `Common::Surface::Path`;
//!   `Files::SourceFile::Fn(<Surface>)`, `Files::GeneratedFile::Fn(<Surface>)`,
//!   `Files::OverrideFile::Fn(<Surface>)`, `Files::TileID::Fn(<Surface>)` and
//!   `Files::Module::Fn(<Surface>)` keep Mountain's public names and return the
//!   same strings as before.
//! - `Extract::FromSource::Fn(<File>)`, `Extract::FromGenerated::Fn(<File>)`,
//!   `Extract::FromOverride::Fn(<File>)`, `Extract::FromFile::Fn(<File>)` and
//!   `Extract::FromTile::Fn(<Tile>) -> Option<&str>` delegate to
//!   `Common::Surface::Path` with `Mountain` as the Element.
//! - `MUST` keep one spelling of the tree roots, index file names and
//!   `Mountain/` tile prefix; the roots are aliases of the Common constants.
//! - Refuses paths outside the tree, paths without a `.rs` suffix, empty
//!   surfaces, and `Module`/`Matrix`/`ILanguageFeaturesService` table files in
//!   the Generated and Override trees with `None` (mechanism:
//!   `Common::Surface::Path::From*`); `FromTile` refuses ids without the
//!   `Mountain/` prefix or with an empty surface.
//!
//! ## Limits
//!
//! - Does not check filesystem existence or validate surface characters.
//! - `FromSource` does not refuse index-like names; only the Generated and
//!   Override trees refuse the table files.
//! - `FromFile` tries Source, then Generated, then Override; callers needing
//!   Override-first lookup precedence must not rely on it.
//!
//! Because: Water, the build script and ProviderLookup must spell the same
//! paths and tile id; Mountain delegates to the single Common owner and keeps
//! these aliases for its existing callers.
//!
//! ## Hierarchy
//!
//! - `Roots`: `Tree` (roots and tile prefix), `File` (table file names).
//! - `Files`: `SourceFile`, `GeneratedFile`, `OverrideFile`, `TileID`,
//!   `Module`.
//! - `Extract`: `FromSource`, `FromGenerated`, `FromOverride`, `FromFile`,
//!   `FromTile`.

pub mod Extract;

pub mod Files;

pub mod Roots;
