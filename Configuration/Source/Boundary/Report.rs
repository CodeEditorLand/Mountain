//! # LibraryMountain::Boundary::Report: product-plane boundary report

/// Builds the boundary report for `MountainRoot`.
///
/// # Errors
///
/// Returns an error when `Cargo.toml`, `README.md` or
/// `Configuration/Generated/Surface/Surfaces.rs` is unreadable, or when a
/// scanned source file is unreadable or the silent-null scan refuses it.
#[cfg(feature = "Surface_Generated")]
pub fn Fn(MountainRoot:&Path) -> Result<Struct, String> {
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

	let Own_Dir =
		std::fs::canonicalize(Configuration.join("Source").join("Boundary"))
			.ok();

	let Own =
		std::fs::canonicalize(Configuration.join("Source").join("Boundary.rs"))
			.ok();

	for Path in Files.iter() {
		if std::fs::canonicalize(Path).ok().is_some_and(|Item| {
			Some(&Item) == Own.as_ref()
				|| Own_Dir.as_ref().is_some_and(|Dir| Item.starts_with(Dir))
		}) {
			continue;
		}

		let Text = std::fs::read_to_string(Path).map_err(|Error| {
			format!("boundary: {}: {Error}", Path.display())
		})?;

		Summary.Files_Scanned += 1;

		let Relative = Path
			.strip_prefix(MountainRoot)
			.unwrap_or(Path)
			.to_string_lossy()
			.replace('\\', "/");

		for (Line, Token) in super::Scan::Scan_Text::Fn(&Text) {
			if Common::Boundary::Rule::TokenAllowed::Fn(&Relative, Token) {
				continue;
			}

			Summary.Forbidden_Refs.push(format!(
				"{}:{}: {}",
				Relative,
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
		&M!((std::fs::read_to_string(MountainRoot.join("Cargo.toml"))) |> Context("boundary: Cargo.toml"))?,
	);

	for Name in ["Classification.json", "RouteState.json"] {
		if Configuration.join(Name).is_file() {
			Summary.Local_Ledgers.push(Name.to_string());
		}
	}

	let Surfaces = M!((std::fs::read_to_string(
		Configuration.join("Generated").join("Surface").join("Surfaces.rs"),
	)) |> Context("boundary: Surfaces.rs"))?;

	Summary.Generated_Rows = Surfaces.matches("Provider: \"").count();

	Summary.Generated_Candidate_Rows =
		Surfaces.matches("State: \"Generated\"").count();

	Summary.Plane_Declared =
		M!((std::fs::read_to_string(MountainRoot.join("README.md"))) |> Context("boundary: README.md"))?
			.contains("Product plane");

	Summary.Silent = Gate::Scan_Tree::Fn(&Configuration.join("Source"))?.Silent;

	Ok(Summary)
}

#[cfg(feature = "Surface_Generated")]
use std::path::{Path, PathBuf};

use crate::Boundary::Summary::Struct;

#[cfg(feature = "Surface_Generated")]
use crate::RPC::Gate;
