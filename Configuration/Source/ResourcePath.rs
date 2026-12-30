//! # LibraryMountain::ResourcePath: generated resource destinations
//!
//! ## Contract
//!
//! - Includes `OUT_DIR/ResourcePath.rs`, the Rust constants the Mountain build
//!   script renders from the one typed `Common::Bundle::ResourceTable`: the
//!   executable-relative `Resource_Root`, one module per host adapter with one
//!   constant per host placement, the derived `Cocoon_Main_Script` entry and
//!   the `Frontend` module for the fixed frontend roots.
//! - Runtime consumers name these constants instead of spelling a
//!   `Resources/...` or `Static/Application/...` path literal.
//!
//! ## Limits
//!
//! - The constants are host-root-relative destinations (`To`); join them to
//!   `Resource_Root` (or `BaseDirectory::Resource`) at the use site.
//! - The module exists only in builds: the build script writes the generated
//!   file before rustc compiles this crate.

include!(concat!(env!("OUT_DIR"), "/ResourcePath.rs"));
