//! # Mountain::Boundary: the product-plane boundary gate
//!
//! ## Contract
//!
//! - `FORBIDDEN_TOKENS`: research/driver artifacts that must never be read by
//!   the product plane (`Keys.json`, `Keys.rs`, `Research/`, `Policy.json`,
//!   `Schema.json`, `Dictionary.json`, `Protocol.json`, `Shortcuts.json`).
//! - `FORBIDDEN_DEPS`: research/driver crates the product build must never
//!   depend on (`Water`, `Schema`, `Policy`, `Extension`, `Harness`, `Oracle`,
//!   `Shock`, `Coverage`, `Parity`, `Reverse`, `Flow`, `Addon`, `Script`,
//!   `Compile`, `Keys`, `Research`, `Driver`).
//! - `Scan_Text(Text) -> Vec<(usize, &'static str)>`: line-numbered hits of a
//!   forbidden token in code lines; `//` comments are not facts.
//! - `Deps_Of(Manifest) -> Vec<String>`: forbidden dependency names declared
//!   under `[dependencies]`, `[build-dependencies]` or `[dev-dependencies]`.
//! - `Facades_Of(Text) -> Vec<(usize, String)>`: `pub use` facade lines found
//!   in product source (borrowed from `Maintain::Boundary`); a facade crossing
//!   a plane is refused.
//! - `Report(MountainRoot, WaterDir) -> Result<Summary, String>`: scans
//!   `Configuration/Source`, `Configuration/Override`,
//!   `Configuration/Generated` and `Configuration/Build.rs` for forbidden
//!   references, `Keys`/`Research` files, forbidden dependencies, local
//!   classification ledgers (`Configuration/Classification.json`,
//!   `Configuration/RouteState.json`), `pub use` facades, the generated row
//!   counts, the passthrough rows the Water route partition does not classify,
//!   the `RouteState.json` switch (`schema`, `states.ProductTile`,
//!   `states.Corroborated`) and the silent-null scan, and checks that
//!   `README.md` declares the Product plane.
//! - `Summary::Passed`: no forbidden references, files, dependencies, local
//!   ledgers or facades, `Silent == 0`, `Unclassified` empty,
//!   `Generated_Candidate_Rows == 0`, `Unpromoted_Generated_Rows == 0` (every
//!   generated surface row is a `ProductTile` or `Classified`),
//!   `Uncorroborated_ProductTiles` empty (every `ProductTile` is in
//!   `states.Corroborated` or carries a `promotions` entry with `Corroborated
//!   && Gate && To == "ProductTile"`, the switch no-jump rule) and
//!   `Plane_Declared`.
//! - `Check(MountainRoot, WaterDir) -> Result<String, String>`: hard gate.
//! - `MUST NOT` read a source key to decide: the only external inputs are the
//!   Water route partition (`Coverage.json` `route`) and the switch ledger
//!   (`RouteState.json`).
//!
//! ## Limits
//!
//! - `Generated_Candidate_Rows` counts every `State: "Generated"` row in
//!   `Configuration/Generated/Surfaces.rs`; after product-only `Emit` every row
//!   is `State: "ProductTile"`, so the count is 0. `Unpromoted_Generated_Rows`
//!   counts every generated surface row whose surface is not in
//!   `states.ProductTile` of `RouteState.json` (missing ledger = zero product
//!   tiles). Both refuse until `Emit` emits only `ProductTile` rows.
//! - Scans text, not a Rust AST; only `//` comments are stripped.
//! - Only compiled with `Water_Generated` (generated row table and route gate).

#[cfg(feature = "Water_Generated")]
use std::path::{Path, PathBuf};

#[cfg(feature = "Water_Generated")]
use bbtree::unsync::BBTreeSet;

/// Research/driver artifacts the product plane must never reference.
#[cfg(feature = "Water_Generated")]
pub const FORBIDDEN_TOKENS:[&str; 8] = [
	"Keys.json",

	"Keys.rs",

	"Research/",

	"Policy.json",

	"Schema.json",

	"Dictionary.json",

	"Protocol.json",

	"Shortcuts.json",
];

/// Research/driver crates the product build must never depend on.
#[cfg(feature = "Water_Generated")]
pub const FORBIDDEN_DEPS:[&str; 17] = [
	"Water",

	"Schema",

	"Policy",

	"Extension",

	"Harness",

	"Oracle",

	"Shock",

	"Coverage",

	"Parity",

	"Reverse",

	"Flow",

	"Addon",

	"Script",

	"Compile",

	"Keys",

	"Research",

	"Driver",
];

/// Product-plane boundary report.
#[cfg(feature = "Water_Generated")]
#[derive(Clone, Debug, Default)]
pub struct Summary {

	/// Product source files scanned.
	pub Files_Scanned:usize,

	/// `file:line: token` rows where a code line references a forbidden token.
	pub Forbidden_Refs:Vec<String>,

	/// `Keys`/`Research` files found under `Configuration` or `Source`.
	pub Research_Files:Vec<String>,

	/// Forbidden dependency names declared in `Cargo.toml`.
	pub Research_Deps:Vec<String>,

	/// Local classification ledgers that must live in Water instead.
	pub Local_Ledgers:Vec<String>,

	/// `pub use` facade lines under `Configuration/Source` (must be none).
	pub Facades:Vec<String>,

	/// Generated surface rows in `Configuration/Generated/Surfaces.rs`.
	pub Generated_Rows:usize,

	/// Generated rows whose `State` is `Generated` (legacy candidate-derived;
	/// 0 when every row is `ProductTile`).
	pub Generated_Candidate_Rows:usize,

	/// `states.ProductTile` count in the Water switch ledger.
	pub Switch_ProductTiles:usize,

	/// `states.Corroborated` count in the Water switch ledger.
	pub Switch_Corroborated:usize,

	/// `states.Classified` count in the Water switch ledger.
	pub Switch_Classified:usize,

	/// Promotions with `Corroborated && Gate` to `ProductTile`.
	pub Switch_Promoted:usize,

	/// Generated surface rows whose surface is not a `ProductTile`.
	pub Unpromoted_Generated_Rows:usize,

	/// `ProductTile` surfaces that are not `Corroborated` (no-jump rule).
	pub Uncorroborated_ProductTiles:Vec<String>,

	/// Whether `README.md` declares the Product plane.
	pub Plane_Declared:bool,

	/// `Passthrough` rows the Water route partition does not classify.
	pub Unclassified:Vec<String>,

	/// Silent-null scan count over `Configuration/Source`.
	pub Silent:usize,
}

#[cfg(feature = "Water_Generated")]
impl Summary {

	/// Whether every product-plane boundary condition holds.
	pub fn Passed(&self) -> bool {
		self.Forbidden_Refs.is_empty()

			&& self.Research_Files.is_empty()

			&& self.Research_Deps.is_empty()

			&& self.Local_Ledgers.is_empty()

			&& self.Facades.is_empty()

			&& self.Silent == 0
			&& self.Unclassified.is_empty()

			&& self.Generated_Candidate_Rows == 0
			&& self.Unpromoted_Generated_Rows == 0
			&& self.Uncorroborated_ProductTiles.is_empty()

			&& self.Plane_Declared
	}

	/// Deterministic one-line detail with every count.
	pub fn Detail(&self) -> String {
		format!(
			"files {} scanned; forbidden refs {} files {} deps {}; local ledgers \
			 {} facades {}; generated rows {} candidate {}; productTiles {} \
			 classified {} unpromoted {} corroborated {} promoted {} \
			 uncorroborated {}; unclassified {}; silent {}; plane {}",
			self.Files_Scanned,

			self.Forbidden_Refs.len(),

			self.Research_Files.len(),

			self.Research_Deps.len(),

			self.Local_Ledgers.len(),

			self.Facades.len(),

			self.Generated_Rows,

			self.Generated_Candidate_Rows,

			self.Switch_ProductTiles,

			self.Switch_Classified,

			self.Unpromoted_Generated_Rows,

			self.Switch_Corroborated,

			self.Switch_Promoted,

			self.Uncorroborated_ProductTiles.len(),

			self.Unclassified.len(),

			self.Silent,

			self.Plane_Declared,
		)
	}
}

/// Line-numbered hits of a forbidden token in code lines.
///
/// `//` comments are not facts and are skipped.
#[cfg(feature = "Water_Generated")]
pub fn Scan_Text(Text:&str) -> Vec<(usize, &'static str)> {

	let mut Out = Vec::new();

	for (Index, Line) in Text.lines().enumerate() {
		let Trimmed = Line.trim_start();

		if Trimmed.starts_with("//") {
			continue;
		}

		let Code = match Line.find("//") {
			Some(At) => &Line[..At],

			None => Line,
		};

		for Token in FORBIDDEN_TOKENS {
			if Code.contains(Token) {
				Out.push((Index + 1, Token));
			}
		}
	}

	Out
}

/// Forbidden dependency names declared in a Cargo manifest.
#[cfg(feature = "Water_Generated")]
pub fn Deps_Of(Manifest:&str) -> Vec<String> {

	let mut Out:Vec<String> = Vec::new();

	let mut Section = String::new();

	for Line in Manifest.lines() {
		let Trimmed = Line.trim();

		if Trimmed.starts_with('[') && Trimmed.ends_with(']') {
			Section = Trimmed.to_string();

			continue;
		}

		if Section != "[dependencies]"
			&& Section != "[build-dependencies]"
			&& Section != "[dev-dependencies]"
		{
			continue;
		}

		let Some(Name) = Trimmed.split('=').next() else {
			continue;
		};

		let Name = Name.trim();

		if FORBIDDEN_DEPS.contains(&Name) {
			Out.push(format!("{}:{}", Section, Name));
		}
	}

	Out
}

/// `pub use` facade lines found in product source, line-numbered.
///
/// Borrowed rule from `Maintain::Boundary`: a `pub use` line is a facade and
/// must not exist under `Configuration/Source`.
#[cfg(feature = "Water_Generated")]
pub fn Facades_Of(Text:&str) -> Vec<(usize, String)> {

	let mut Out:Vec<(usize, String)> = Vec::new();

	for (Index, Line) in Text.lines().enumerate() {
		let Trimmed = Line.trim_start();

		if Trimmed.starts_with("pub use ") {
			Out.push((Index + 1, Trimmed.to_string()));
		}
	}

	Out
}

/// Collects files under `Dir` whose path contains one of `Names`.
#[cfg(feature = "Water_Generated")]
fn Named_Files(Dir:&Path, Names:&[&str], Out:&mut Vec<String>) {

	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			Named_Files(&Path, Names, Out);

			continue;
		}

		let Name = Path
			.file_name()
			.and_then(|Item| Item.to_str())
			.unwrap_or("")
			.to_string();

		if Names.contains(&Name.as_str()) {
			Out.push(Path.display().to_string());
		}
	}
}

/// Collects every `*.rs` under `Dir`, sorted.
#[cfg(feature = "Water_Generated")]
fn Rust_Files(Dir:&Path, Out:&mut Vec<PathBuf>) {

	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			Rust_Files(&Path, Out);
		} else if Path.extension().and_then(|Item| Item.to_str()) == Some("rs")

		{
			Out.push(Path);
		}
	}
}

/// Builds the boundary report for `MountainRoot` against `WaterDir`.
///
/// # Errors
///
/// Returns an error when `Cargo.toml` or `Configuration/Generated/Surfaces.rs`
/// is unreadable, or when the Water route partition or a source file is
/// unreadable.
#[cfg(feature = "Water_Generated")]
pub fn Report(MountainRoot:&Path, WaterDir:&Path) -> Result<Summary, String> {

	use crate::{Generated::Index::Surfaces::SURFACES, RPC::Gate};

	let Configuration = MountainRoot.join("Configuration");

	let mut Summary = Summary::default();

	let mut Files:Vec<PathBuf> = Vec::new();

	for Dir in ["Source", "Override", "Generated"] {
		Rust_Files(&Configuration.join(Dir), &mut Files);
	}

	let Build = Configuration.join("Build.rs");

	if Build.is_file() {
		Files.push(Build);
	}

	Files.sort();

	let Own =
		std::fs::canonicalize(Configuration.join("Source").join("Boundary.rs"))
			.ok();

	for Path in Files.iter() {
		if std::fs::canonicalize(Path)
			.ok()
			.is_some_and(|Item| Some(&Item) == Own.as_ref())

		{
			continue;
		}

		let Text = std::fs::read_to_string(Path).map_err(|Error| {
			format!("boundary: {}: {Error}", Path.display())
		})?;

		Summary.Files_Scanned += 1;

		for (Line, Token) in Scan_Text(&Text) {
			let Relative = Path
				.strip_prefix(MountainRoot)
				.unwrap_or(Path)
				.display()
				.to_string();

			Summary
				.Forbidden_Refs
				.push(format!("{}:{}: {}", Relative, Line, Token));
		}

		if Path
			.strip_prefix(&Configuration)
			.ok()
			.and_then(|Rest| Rest.to_str())
			.is_some_and(|Rest| Rest.starts_with("Source"))

		{
			let Relative = Path
				.strip_prefix(MountainRoot)
				.unwrap_or(Path)
				.display()
				.to_string();

			for (Line, Text) in Facades_Of(&Text) {
				Summary
					.Facades
					.push(format!("{}:{}: {}", Relative, Line, Text));
			}
		}
	}

	let mut Research:Vec<String> = Vec::new();

	for Dir in [Configuration.clone(), MountainRoot.join("Source")] {
		Named_Files(&Dir, &["Keys.json", "Keys.rs"], &mut Research);
	}

	Research.sort();

	Summary.Research_Files = Research;

	let Manifest = std::fs::read_to_string(MountainRoot.join("Cargo.toml"))
		.map_err(|Error| format!("boundary: Cargo.toml: {Error}"))?;

	Summary.Research_Deps = Deps_Of(&Manifest);

	for Name in ["Classification.json", "RouteState.json"] {
		let Path = Configuration.join(Name);

		if Path.is_file() {
			Summary.Local_Ledgers.push(Name.to_string());
		}
	}

	let Surfaces = std::fs::read_to_string(
		Configuration.join("Generated").join("Surfaces.rs"),
	)
	.map_err(|Error| format!("boundary: Surfaces.rs: {Error}"))?;

	Summary.Generated_Rows = Surfaces.matches("Provider: \"").count();

	Summary.Generated_Candidate_Rows =
		Surfaces.matches("State: \"Generated\"").count();

	let mut Product_Tiles:BBTreeSet<String> = BBTreeSet::new();

	let mut Corroborated:BBTreeSet<String> = BBTreeSet::new();

	let mut Promoted:BBTreeSet<String> = BBTreeSet::new();

	let mut Classified_States:BBTreeSet<String> = BBTreeSet::new();

	let RouteState_Path = WaterDir.join("RouteState.json");

	if RouteState_Path.is_file() {
		let Text =
			std::fs::read_to_string(&RouteState_Path).map_err(|Error| {
				format!("boundary: {}: {Error}", RouteState_Path.display())
			})?;

		let Value:serde_json::Value =
			serde_json::from_str(&Text).map_err(|Error| {
				format!("boundary: {}: {Error}", RouteState_Path.display())
			})?;

		match Value.get("schema").and_then(serde_json::Value::as_str) {
			Some("RouteState/0.1.0") => {},

			Other => {
				return Err(format!(
					"boundary: {}: unsupported schema {:?}",

					RouteState_Path.display(),

					Other
				));
			},
		}

		for (Key, Set) in [
			("ProductTile", &mut Product_Tiles),

			("Corroborated", &mut Corroborated),

			("Classified", &mut Classified_States),
		] {
			if let Some(Items) = Value
				.pointer(&format!("/states/{}", Key))
				.and_then(serde_json::Value::as_array)

			{
				for Item in Items {
					if let Some(Name) = Item.as_str() {
						Set.insert(Name.to_string());
					}
				}
			}
		}

		// A `ProductTile` that left `Corroborated` through a promotion keeps
		// its corroboration evidence: `Corroborated && Gate && To ==
		// "ProductTile"` is the switch's only legal promotion.
		if let Some(Items) =
			Value.get("promotions").and_then(serde_json::Value::as_array)

		{
			for Item in Items {
				let Surface = Item
					.get("Surface")
					.and_then(serde_json::Value::as_str)
					.unwrap_or("");

				let Corroborated_Flag = Item
					.get("Corroborated")
					.and_then(serde_json::Value::as_bool)
					.unwrap_or(false);

				let Gate = Item
					.get("Gate")
					.and_then(serde_json::Value::as_bool)
					.unwrap_or(false);

				let To = Item
					.get("To")
					.and_then(serde_json::Value::as_str)
					.unwrap_or("");

				if !Surface.is_empty()

					&& Corroborated_Flag
					&& Gate
					&& To == "ProductTile"
				{
					Promoted.insert(Surface.to_string());
				}
			}
		}
	}

	Summary.Switch_ProductTiles = Product_Tiles.len();

	Summary.Switch_Corroborated = Corroborated.len();

	Summary.Switch_Classified = Classified_States.len();

	Summary.Switch_Promoted = Promoted.len();

	Summary.Uncorroborated_ProductTiles = Product_Tiles
		.iter()
		.filter(|Surface| {
			!Corroborated.contains(*Surface) && !Promoted.contains(*Surface)
		})
		.cloned()
		.collect();

	Summary.Unpromoted_Generated_Rows = SURFACES
		.iter()
		.filter(|Row| {
			!Product_Tiles.contains(Row.Surface)

				&& !Classified_States.contains(Row.Surface)
		})
		.count();

	let Readme = std::fs::read_to_string(MountainRoot.join("README.md"))
		.map_err(|Error| format!("boundary: README.md: {Error}"))?;

	Summary.Plane_Declared = Readme.contains("Product plane");

	let Classified = Gate::Route_Classified(WaterDir)?;

	Summary.Unclassified = SURFACES
		.iter()
		.filter(|Row| Row.Provider == "Passthrough")
		.map(|Row| Row.Surface.to_string())
		.filter(|Surface| !Classified.contains(Surface))
		.collect();

	Summary.Silent = Gate::Scan_Tree(&Configuration.join("Source"))?.Silent;

	Ok(Summary)
}

/// Hard boundary gate: returns the exact counts when green, refuses otherwise.
///
/// # Errors
///
/// Returns the `Report` error or the refusal detail with every count.
#[cfg(feature = "Water_Generated")]
pub fn Check(MountainRoot:&Path, WaterDir:&Path) -> Result<String, String> {

	let Summary = Report(MountainRoot, WaterDir)?;

	if Summary.Passed() {
		Ok(Summary.Detail())
	} else {
		Err(format!("mountain_boundary refused: {}", Summary.Detail()))
	}
}
