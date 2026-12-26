//! # LibraryMountain::Boundary::Report: product-plane boundary report

/// Builds the boundary report for `MountainRoot` against `WaterDir`.
///
/// # Errors
///
/// Returns an error when `Cargo.toml` or
/// `Configuration/Generated/Water/Surfaces.rs` is unreadable, or when the Water
/// route partition or a source file is unreadable.
#[cfg(feature = "Water_Generated")]
pub fn Fn(MountainRoot:&Path, WaterDir:&Path) -> Result<Struct, String> {

	let Configuration = MountainRoot.join("Configuration");

	let mut Summary = Struct::default();

	let mut Files:Vec<PathBuf> = Vec::new();

	for Dir in ["Source", "Override", "Generated"] {
		super::Scan::Rust_Files::Fn(&Configuration.join(Dir), &mut Files);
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

		for (Line, Token) in super::Scan::Scan_Text::Fn(&Text) {
			Summary.Forbidden_Refs.push(format!(
				"{}:{}: {}",

				Path.strip_prefix(MountainRoot)
					.unwrap_or(Path)
					.display()
					.to_string(),

				Line,

				Token
			));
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

			for (Line, Text) in super::Scan::Facades_Of::Fn(&Text) {
				Summary
					.Facades
					.push(format!("{}:{}: {}", Relative, Line, Text));
			}
		}
	}

	let mut Research:Vec<String> = Vec::new();

	for Dir in [Configuration.clone(), MountainRoot.join("Source")] {
		super::Scan::Named_Files::Fn(
			&Dir,

			&["Keys.json", "Keys.rs"],

			&mut Research,
		);
	}

	Research.sort();

	Summary.Research_Files = Research;

	Summary.Research_Deps = super::Scan::Deps_Of::Fn(
		&std::fs::read_to_string(MountainRoot.join("Cargo.toml"))
			.map_err(|Error| format!("boundary: Cargo.toml: {Error}"))?,
	);

	for Name in ["Classification.json", "RouteState.json"] {
		if Configuration.join(Name).is_file() {
			Summary.Local_Ledgers.push(Name.to_string());
		}
	}

	let Surfaces = std::fs::read_to_string(
		Configuration.join("Generated").join("Water").join("Surfaces.rs"),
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
			Some("RouteState/0.0.1") => {},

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

				if !Surface.is_empty()

					&& Item
						.get("Corroborated")
						.and_then(serde_json::Value::as_bool)
						.unwrap_or(false)

					&& Item
						.get("Gate")
						.and_then(serde_json::Value::as_bool)
						.unwrap_or(false)

					&& Item
						.get("To")
						.and_then(serde_json::Value::as_str)
						.unwrap_or("")

						== "ProductTile"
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

	Summary.Plane_Declared =
		std::fs::read_to_string(MountainRoot.join("README.md"))
			.map_err(|Error| format!("boundary: README.md: {Error}"))?
			.contains("Product plane");

	let Classified = Gate::Route_Classified::Fn(WaterDir)?;

	Summary.Unclassified = SURFACES
		.iter()
		.filter(|Row| Row.Provider == "Passthrough")
		.map(|Row| Row.Surface.to_string())
		.filter(|Surface| !Classified.contains(Surface))
		.collect();

	Summary.Silent = Gate::Scan_Tree::Fn(&Configuration.join("Source"))?.Silent;

	use crate::{Generated::Index::Surfaces::SURFACES, RPC::Gate};

	Ok(Summary)
}

#[cfg(feature = "Water_Generated")]
use std::path::{Path, PathBuf};

#[cfg(feature = "Water_Generated")]
use bbtree::unsync::BBTreeSet;

use crate::Boundary::Summary::Struct;
