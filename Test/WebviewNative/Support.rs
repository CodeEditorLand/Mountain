//! # LibraryMountain::Test::WebviewNative::Support: shared static-gate helper

/// Returns source text with full-line `//` comments removed.
///
/// Line comments (including `///` and `//!` doc comments) describe intended
/// behavior; the gates assert on executable text so a stale comment can neither
/// satisfy nor violate a gate.
pub fn Code_Only(Text:&str) -> String {

	Text.lines()
		.filter(|Line| !Line.trim_start().starts_with("//"))
		.collect::<Vec<_>>()
		.join("\n")
}
