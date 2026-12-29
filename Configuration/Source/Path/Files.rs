//! # LibraryMountain::Path::Files: path builders
//!
//! ## Contract
//!
//! - `SourceFile` and `TileID`: builders that keep Mountain's public names and
//!   delegate to `Common::Surface::Path`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each builder.

pub mod SourceFile;

pub mod TileID;
