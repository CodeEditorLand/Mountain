//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Engine::Engine_Range_Allows: Engine_Range_Allows

/// Whether an `engines.vscode` range accepts `ProductVersion`, mirroring VS
/// Code's `isEngineValid` range semantics (caret, `>=`, wildcards, specificity
/// and the `<1.0.0` compatibility rule). No product date is supplied, so a
/// range's `notBefore` suffix is not enforced.
pub fn Fn(Range:&str, ProductVersion:&str) -> bool {

	Hosted::ExtensionCompatibility::Engine_Range_Allows(Range, ProductVersion)
}
