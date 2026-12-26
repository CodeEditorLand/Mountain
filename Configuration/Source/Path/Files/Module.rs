//! # LibraryMountain::Path::Files::Module: module identifier

/// Module identifier for `Surface` in a `Module.rs` index: the surface with
/// `/` replaced by `_`.
pub fn Fn(Surface:&str) -> String {

	Common::Surface::Path::Build::Module::Fn(Surface)
}
