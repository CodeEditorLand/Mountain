//! # LibraryMountain::Boundary::Scan: product-plane text and file scans
//!
//! ## Contract
//!
//! - `Scan_Text::Fn(Text) -> Vec<(usize, &'static str)>`: line-numbered hits of
//!   a forbidden token in code lines; `//` comments are not facts.
//! - `Deps_Of::Fn(Manifest) -> Vec<String>`: forbidden dependency names
//!   declared under `[dependencies]`, `[build-dependencies]` or
//!   `[dev-dependencies]`.
//! - `Facades_Of::Fn(Text) -> Vec<(usize, String)>`: `pub use` facade lines
//!   found in product source (borrowed from `Maintain::Boundary`); a facade
//!   crossing a plane is refused.
//! - `Named_Files::Fn` / `Rust_Files::Fn`: tree file collection helpers.
//! - `MUST` borrow the rules from `Common::Boundary`; no local copy.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; only `//` comments are stripped.
//! - Requires `Surface_Generated` (generated row table and route gate).
//! - Nothing at this level: declaration file; the children own each scan.

pub mod Deps_Of;

pub mod Facades_Of;

pub mod Named_Files;

pub mod Rust_Files;

pub mod Scan_Text;
