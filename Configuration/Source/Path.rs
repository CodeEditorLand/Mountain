//! # LibraryMountain::Path: the owner-named tree path scheme
//!
//! ## Contract
//!
//! - `SourceFile(<Surface>)`, `GeneratedFile(<Surface>)`,
//!   `OverrideFile(<Surface>)`, `TileID(<Surface>)` and `Module(<Surface>)`:
//!   build the three tree paths, `Mountain/<Surface>` tile id and `_`-joined
//!   module identifier from the tree constants.
//! - `FromSource(<File>)`, `FromGenerated(<File>)`, `FromOverride(<File>)`,
//!   `FromFile(<File>)` and `FromTile(<Tile>) -> Option<&str>`: extract a
//!   surface id from a path or tile id.
//! - `MUST` keep one spelling of the tree roots, index file names and
//!   `Mountain/` tile prefix.
//! - Refuses paths outside the tree, paths without a `.rs` suffix, empty
//!   surfaces, and `Module`/`Matrix`/`ILanguageFeaturesService` table files in
//!   the Generated and Override trees with `None` (mechanism:
//!   `strip_*`/`match`); `FromTile` refuses ids without the `Mountain/` prefix
//!   or with an empty surface (mechanism: `strip_prefix`/`then_some`).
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
//! paths and tile id, so deriving them here keeps one spelling instead of a
//! literal in each consumer.

/// Root of the Configuration trees, relative to the Mountain root.
pub const Root:&str = "Configuration";

/// Hand-authored source tree.
pub const SourceRoot:&str = "Configuration/Source";

/// Water-generated tile tree.
pub const GeneratedRoot:&str = "Configuration/Generated/Water";

/// Build-generated source tree (the expanded tables `Build` writes).
pub const SourceGeneratedRoot:&str = "Configuration/Generated/Rest";

/// Authored override tree.
pub const OverrideRoot:&str = "Configuration/Override/Water";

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
	format!("{SourceRoot}/{Surface}.rs")
}

/// Generated file for `Surface`: `Configuration/Generated/Water/<Surface>.rs`.
pub fn GeneratedFile(Surface:&str) -> String {
	format!("{GeneratedRoot}/{Surface}.rs")
}

/// Override file for `Surface`: `Configuration/Override/Water/<Surface>.rs`.
pub fn OverrideFile(Surface:&str) -> String {
	format!("{OverrideRoot}/{Surface}.rs")
}

/// Tile id for `Surface`: `Mountain/<Surface>`.
pub fn TileID(Surface:&str) -> String { format!("{TilePrefix}{Surface}") }

/// Module identifier for `Surface` in a `Module.rs` index: the surface with
/// `/` replaced by `_`.
pub fn Module(Surface:&str) -> String { Surface.replace('/', "_") }

/// Surface id from a manual source file path.
pub fn FromSource(File:&str) -> Option<&str> {
	FromTree(SourceRoot, File, false)
}

/// Surface id from a generated file path; refuses the tree's index files.
pub fn FromGenerated(File:&str) -> Option<&str> {
	FromTree(GeneratedRoot, File, true)
}

/// Surface id from an override file path; refuses the tree's index files.
pub fn FromOverride(File:&str) -> Option<&str> {
	FromTree(OverrideRoot, File, true)
}

/// Surface id from a file in any of the three trees.
pub fn FromFile(File:&str) -> Option<&str> {
	FromSource(File)
		.or_else(|| FromGenerated(File))
		.or_else(|| FromOverride(File))
}

/// Surface id from a tile id; `None` unless it starts with `Mountain/`.
pub fn FromTile(Tile:&str) -> Option<&str> {
	let Surface = Tile.strip_prefix(TilePrefix)?;

	(!Surface.is_empty()).then_some(Surface)
}

/// Extracts the surface id under `Prefix`, requiring a `/` separator and `.rs`
/// suffix, and optionally refusing index names.
fn FromTree<'a>(
	Prefix:&str,

	File:&'a str,

	RefuseIndex:bool,
) -> Option<&'a str> {
	let Relative = File.strip_prefix(Prefix)?.strip_prefix('/')?;

	let Surface = Relative.strip_suffix(".rs")?;

	if Surface.is_empty() {
		return None;
	}

	if RefuseIndex
		&& matches!(Surface, "Module" | "Matrix" | "ILanguageFeaturesService")
	{
		return None;
	}

	Some(Surface)
}
