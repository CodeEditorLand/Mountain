//! # Mountain::Path: the Source/Generated/Override path scheme
//!
//! ## What this is
//!
//! The single owner of the mapping between a **surface id** and the three
//! files that can carry it. A surface id is the slash-separated relative path
//! of a hand-authored file under `Configuration/Source/`, without the `.rs`
//! suffix; its file stem follows the house naming (singular, acronyms
//! uppercase, PascalCase, one concept per file), e.g.
//! `VSCodeAPI/languages/registerDefinitionProvider`.
//!
//! | Tree | File (relative to the Mountain root) | Owner |
//! | --- | --- | --- |
//! | Manual Source | `Configuration/Source/<Surface>.rs` | hand-authored; wins over everything |
//! | Override | `Configuration/Override/<Surface>.rs` | authored; wins over Generated |
//! | Generated | `Configuration/Generated/<Surface>.rs` | Water (`Water emit`); never edited by hand |
//!
//! The tile id is `Mountain/<Surface>`: the key Water writes into
//! `Generated/Matrix.rs` and that lookup matches against a surface id.
//!
//! Index files sit at the root of the generated and override trees:
//! `Configuration/Generated/Module.rs` (modules) and
//! `Configuration/Generated/Matrix.rs` (tile rows), and the same two files in
//! `Configuration/Override/`. `Configuration/Generated/FeatureSurface.rs` is
//! Water's `ProviderType` -> surface-id map; it is generated, not a tile.
//!
//! Precedence for one surface: manual Source -> Override -> Generated ->
//! wildcard `*` Passthrough.
//!
//! `Configuration/Source/Generated/` is a different, build-derived `Table!`
//! tree; it is not Water's `Configuration/Generated/` tile tree.
//!
//! ## Why it exists
//!
//! Water, the build script and ProviderLookup must spell the same paths and
//! tile id. Deriving them here keeps one spelling instead of a literal in each
//! consumer.
//!
//! ## What it refuses
//!
//! - A path or tile id outside the scheme: `None`, never a guessed surface id.
//! - Index files (`Module.rs`, `Matrix.rs`, `FeatureSurface.rs`) as surfaces.

/// Root of the Configuration trees, relative to the Mountain root.
pub const Root:&str = "Configuration";

/// Hand-authored source tree.
pub const SourceRoot:&str = "Configuration/Source";

/// Water-generated tile tree.
pub const GeneratedRoot:&str = "Configuration/Generated";

/// Authored override tree.
pub const OverrideRoot:&str = "Configuration/Override";

/// Tile-id prefix for Mountain.
pub const TilePrefix:&str = "Mountain/";

/// Generated module index.
pub const GeneratedModuleFile:&str = "Configuration/Generated/Module.rs";

/// Generated tile table.
pub const GeneratedMatrixFile:&str = "Configuration/Generated/Matrix.rs";

/// Generated `ProviderType` -> surface-id map.
pub const GeneratedFeatureSurfaceFile:&str =
	"Configuration/Generated/FeatureSurface.rs";

/// Override module index.
pub const OverrideModuleFile:&str = "Configuration/Override/Module.rs";

/// Override tile table.
pub const OverrideMatrixFile:&str = "Configuration/Override/Matrix.rs";

/// Manual source file for `Surface`: `Configuration/Source/<Surface>.rs`.
pub fn SourceFile(Surface:&str) -> String {
	format!("{SourceRoot}/{Surface}.rs")
}

/// Generated file for `Surface`: `Configuration/Generated/<Surface>.rs`.
pub fn GeneratedFile(Surface:&str) -> String {
	format!("{GeneratedRoot}/{Surface}.rs")
}

/// Override file for `Surface`: `Configuration/Override/<Surface>.rs`.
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

	if RefuseIndex && matches!(Surface, "Module" | "Matrix" | "FeatureSurface")
	{
		return None;
	}

	Some(Surface)
}
