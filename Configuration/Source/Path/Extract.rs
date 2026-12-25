//! # LibraryMountain::Path::Extract: surface id extractors
//!
//! ## Contract
//!
//! - `FromSource`, `FromGenerated`, `FromOverride`, `FromFile` and `FromTile`
//!   delegate to `Common::Surface::Path` with `Mountain` as the Element.
//! - Refuses paths outside the tree, paths without a `.rs` suffix, empty
//!   surfaces, and `Module`/`Matrix`/`ILanguageFeaturesService` table files in
//!   the Generated and Override trees with `None` (mechanism:
//!   `Common::Surface::Path::From*`); `FromTile` refuses ids without the
//!   `Mountain/` prefix or with an empty surface.
//!
//! ## Limits
//!
//! - `FromSource` does not refuse index-like names; only the Generated and
//!   Override trees refuse the table files.
//! - `FromFile` tries Source, then Generated, then Override; callers needing
//!   Override-first lookup precedence must not rely on it.
//! - Nothing at this level: declaration file; the children own each extractor.

pub mod FromFile;

pub mod FromGenerated;

pub mod FromOverride;

pub mod FromSource;

pub mod FromTile;
