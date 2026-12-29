//! # LibraryMountain::Path::Extract: surface id extractors
//!
//! ## Contract
//!
//! - `FromSource` and `FromTile` delegate to `Common::Surface::Path` with
//!   `Mountain` as the Element.
//! - Refuses paths outside the tree, paths without a `.rs` suffix and empty
//!   surfaces with `None` (mechanism: `Common::Surface::Path::From*`);
//!   `FromTile` refuses ids without the `Mountain/` prefix or with an empty
//!   surface.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each extractor.

pub mod FromSource;

pub mod FromTile;
