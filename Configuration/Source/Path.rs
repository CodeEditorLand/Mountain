//! # LibraryMountain::Path: the owner-named tree path scheme
//!
//! ## Contract
//!
//! - Delegates every root, builder and extractor to `Common::Surface::Path`;
//!   `SourceFile(<Surface>)`, `GeneratedFile(<Surface>)`,
//!   `OverrideFile(<Surface>)`, `TileID(<Surface>)` and `Module(<Surface>)`
//!   keep Mountain's public names and return the same strings as before.
//! - `FromSource(<File>)`, `FromGenerated(<File>)`, `FromOverride(<File>)`,
//!   `FromFile(<File>)` and `FromTile(<Tile>) -> Option<&str>` delegate to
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

/// Root of the Configuration trees, relative to the Mountain root.
pub const Root:&str = Common::Surface::Path::Root;

/// Hand-authored source tree.
pub const SourceRoot:&str = Common::Surface::Path::SourceRoot;

/// Water-generated tile tree.
pub const GeneratedRoot:&str = Common::Surface::Path::WaterGeneratedRoot;

/// Build-generated source tree (the expanded tables `Build` writes).
pub const SourceGeneratedRoot:&str = Common::Surface::Path::RestGeneratedRoot;

/// Authored override tree.
pub const OverrideRoot:&str = Common::Surface::Path::WaterOverrideRoot;

/// Tile-id prefix for Mountain.
pub const TilePrefix:&str = "Mountain/";

/// Generated module index.
pub const GeneratedModuleFile:&str = "Configuration/Generated/Water/Module.rs";

/// Generated tile table.
pub const GeneratedMatrixFile:&str = "Configuration/Generated/Water/Matrix.rs";

/// Generated `ProviderType` -> surface-id map (`ILanguageFeaturesService.rs`;
/// the `.json` sibling is `ILanguageFeaturesService.json`).
pub const GeneratedFeatureSurfaceFile:&str =
	"Configuration/Generated/Water/ILanguageFeaturesService.rs";

/// Override module index.
pub const OverrideModuleFile:&str = "Configuration/Override/Water/Module.rs";

/// Override tile table.
pub const OverrideMatrixFile:&str = "Configuration/Override/Water/Matrix.rs";

/// Manual source file for `Surface`: `Configuration/Source/<Surface>.rs`.
pub fn SourceFile(Surface:&str) -> String {
	Common::Surface::Path::SourceFile(Surface)
}

/// Generated file for `Surface`: `Configuration/Generated/Water/<Surface>.rs`.
pub fn GeneratedFile(Surface:&str) -> String {
	Common::Surface::Path::GeneratedFile(Surface)
}

/// Override file for `Surface`: `Configuration/Override/Water/<Surface>.rs`.
pub fn OverrideFile(Surface:&str) -> String {
	Common::Surface::Path::OverrideFile(Surface)
}

/// Tile id for `Surface`: `Mountain/<Surface>`.
pub fn TileID(Surface:&str) -> String {
	Common::Surface::Path::TileID("Mountain", Surface)
}

/// Module identifier for `Surface` in a `Module.rs` index: the surface with
/// `/` replaced by `_`.
pub fn Module(Surface:&str) -> String { Common::Surface::Path::Module(Surface) }

/// Surface id from a manual source file path.
pub fn FromSource(File:&str) -> Option<&str> {
	Common::Surface::Path::FromSource(File)
}

/// Surface id from a generated file path; refuses the tree's index files.
pub fn FromGenerated(File:&str) -> Option<&str> {
	Common::Surface::Path::FromGenerated(File)
}

/// Surface id from an override file path; refuses the tree's index files.
pub fn FromOverride(File:&str) -> Option<&str> {
	Common::Surface::Path::FromOverride(File)
}

/// Surface id from a file in any of the three trees.
pub fn FromFile(File:&str) -> Option<&str> {
	Common::Surface::Path::FromFile(File)
}

/// Surface id from a tile id; `None` unless it starts with `Mountain/`.
pub fn FromTile(Tile:&str) -> Option<&str> {
	Common::Surface::Path::FromTile("Mountain", Tile)
}
