//! # LibraryMountain::Path::Files: path builders
//!
//! ## Contract
//!
//! - `SourceFile`, `GeneratedFile`, `OverrideFile`, `TileID` and `Module`:
//!   builders that keep Mountain's public names and delegate to
//!   `Common::Surface::Path`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each builder.

pub mod GeneratedFile;

pub mod Module;

pub mod OverrideFile;

pub mod SourceFile;

pub mod TileID;
